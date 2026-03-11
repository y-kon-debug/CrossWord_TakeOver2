use anyhow::{anyhow, Result};
use reqwest::Client;
use scraper::{Html, Selector};
use url::Url;

use crate::format_text;

/// Extract text from a web URL.
///
/// This function fetches HTML content from the given URL and extracts readable text content.
/// It focuses on main content areas and excludes navigation, headers, footers, and other
/// non-content elements.
///
/// # Arguments
///
/// * `url` - The HTTP/HTTPS URL to fetch and extract text from
///
/// # Returns
///
/// * `Result<String>` - Extracted text from the web page, or an error if fetching/parsing fails
///
/// # Examples
///
/// ```no_run
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// use pdf_text_extractor::extract_from_url;
///
/// let text = extract_from_url("https://example.com").await?;
/// println!("{}", text);
/// # Ok(())
/// # }
/// ```
pub async fn extract_from_url(url: &str) -> Result<String> {
    // Validate URL
    let parsed_url = validate_url(url)?;

    // Fetch HTML content
    let html_content = fetch_html_content(parsed_url.as_str()).await?;

    // Extract text from HTML
    let extracted_text = extract_text_from_html(&html_content)?;

    let formated_text = format_text(&extracted_text);

    Ok(formated_text)
}

/// Validate and parse URL.
fn validate_url(url: &str) -> Result<Url> {
    let parsed = Url::parse(url)
        .map_err(|e| anyhow!("Invalid URL '{}': {}", url, e))?;

    // Ensure it's HTTP or HTTPS
    match parsed.scheme() {
        "http" | "https" => Ok(parsed),
        scheme => Err(anyhow!("Unsupported URL scheme '{}'. Only HTTP and HTTPS are supported", scheme).into()),
    }
}

/// Fetch HTML content from URL.
async fn fetch_html_content(url: &str) -> Result<String> {
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::default()) // Auto-follow redirects with no limit
        .build()
        .map_err(|e| anyhow!("Failed to create HTTP client: {}", e))?;

    let response = client
        .get(url)
        .header("User-Agent", "pdf-text-extractor/0.1.0")
        .send()
        .await
        .map_err(|e| anyhow!("HTTP request failed for '{}': {}", url, e))?;

    // Check if the request was successful
    if !response.status().is_success() {
        return Err(anyhow!("HTTP request failed with status {}: {}", response.status(), url).into());
    }

    let html = response
        .text()
        .await
        .map_err(|e| anyhow!("Failed to read response body: {}", e))?;

    Ok(html)
}

/// Extract readable text content from HTML.
fn extract_text_from_html(html: &str) -> Result<String> {
    let document = Html::parse_document(html);
    let mut text_parts = Vec::new();

    // Try to find main content areas first, in order of preference
    let content_selectors = [
        "main",
        "article",
        "[role=main]",
        "#main",
        "#content",
        ".content",
        ".main-content",
        ".post-content",
        ".entry-content",
        ".article-content",
    ];

    let mut found_main_content = false;

    // Try to extract from main content areas
    for selector_str in &content_selectors {
        if let Ok(selector) = Selector::parse(selector_str) {
            for element in document.select(&selector) {
                let content_text = extract_text_from_element(&element);
                if !content_text.trim().is_empty() {
                    text_parts.push(content_text);
                    found_main_content = true;
                }
            }

            // If we found content in main areas, don't look further
            if found_main_content {
                break;
            }
        }
    }

    // If no main content found, fallback to general text extraction
    if !found_main_content {
        // Extract from paragraphs and headings
        let text_selectors = ["p", "h1", "h2", "h3", "h4", "h5", "h6"];

        for selector_str in &text_selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                for element in document.select(&selector) {
                    let text = extract_text_from_element(&element);
                    if !text.trim().is_empty() {
                        text_parts.push(text);
                    }
                }
            }
        }
    }

    if text_parts.is_empty() {
        return Err(anyhow!("No readable text content found in HTML"));
    }

    let extracted_text = text_parts.join("");
    Ok(extracted_text)
}

/// Extract text content from a single HTML element, excluding unwanted elements.
fn extract_text_from_element(element: &scraper::ElementRef) -> String {
    // Create a new document without excluded elements by getting the inner HTML
    // and parsing it again after removing unwanted elements
    let html_string = element.html();

    // Parse the HTML to remove unwanted elements
    let temp_doc = Html::parse_fragment(&html_string);

    // Extract text from specific elements only
    let text_selectors = ["p", "h1", "h2", "h3", "h4", "h5", "h6", "div", "span", "a", "li", "td", "th"];
    let mut text_parts = Vec::new();

    for selector_str in &text_selectors {
        if let Ok(selector) = Selector::parse(selector_str) {
            for elem in temp_doc.select(&selector) {
                // Skip if this element is inside an excluded element
                if should_skip_element(&elem) {
                    continue;
                }

                // Get the text content of this element (only direct text, not descendants)
                let text = elem.text().collect::<Vec<_>>().join(" ").trim().to_string();
                if !text.is_empty() {
                    text_parts.push(text);
                }
            }
        }
    }

    // If no specific elements found, fall back to getting all text
    if text_parts.is_empty() {
        let all_text = element.text().collect::<Vec<_>>().join(" ");
        return clean_text(&all_text);
    }

    // Join and clean up the text
    let combined_text = text_parts.join("\n");
    clean_text(&combined_text)
}

/// Check if an element should be skipped based on its ancestors or attributes.
fn should_skip_element(element: &scraper::ElementRef) -> bool {
    // Check if the element itself or any of its ancestors should be excluded
    let exclude_tags = ["script", "style", "nav", "header", "footer", "aside", "noscript",
                       "iframe", "object", "embed", "applet", "canvas", "svg"];
    let exclude_classes = ["navigation", "nav", "menu", "sidebar", "advertisement", "ads",
                          "social-share", "comments", "comment", "metadata", "meta",
                          "css", "javascript", "js", "style-block", "inline-style"];

    // Check current element
    let tag_name = element.value().name();
    if exclude_tags.contains(&tag_name) {
        return true;
    }

    // Check for inline styles (skip elements with style attributes)
    if element.value().attr("style").is_some() {
        return true;
    }

    // Check for JavaScript event handlers
    let js_attributes = ["onclick", "onload", "onmouseover", "onmouseout", "onfocus",
                        "onblur", "onchange", "onsubmit", "onkeyup", "onkeydown"];
    for attr in &js_attributes {
        if element.value().attr(attr).is_some() {
            return true;
        }
    }

    // Check classes
    if let Some(class_attr) = element.value().attr("class") {
        for exclude_class in &exclude_classes {
            if class_attr.contains(exclude_class) {
                return true;
            }
        }
    }

    // Check for CSS-related IDs
    if let Some(id_attr) = element.value().attr("id") {
        let css_related_ids = ["style", "css", "javascript", "js"];
        for css_id in &css_related_ids {
            if id_attr.contains(css_id) {
                return true;
            }
        }
    }

    // Check aria-hidden
    if let Some(aria_hidden) = element.value().attr("aria-hidden") {
        if aria_hidden == "true" {
            return true;
        }
    }

    // Skip elements with display: none (if somehow they made it through)
    if let Some(style) = element.value().attr("style") {
        if style.contains("display:none") || style.contains("display: none") {
            return true;
        }
    }

    false
}

/// Clean up extracted text.
fn clean_text(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_url() {
        // Valid URLs
        assert!(validate_url("https://example.com").is_ok());
        assert!(validate_url("http://example.com").is_ok());
        assert!(validate_url("https://example.com/path?query=value").is_ok());

        // Invalid URLs
        assert!(validate_url("ftp://example.com").is_err());
        assert!(validate_url("not-a-url").is_err());
        assert!(validate_url("").is_err());
    }

    #[test]
    fn test_extract_text_from_html() {
        let html = r#"
            <html>
            <head><title>Test</title></head>
            <body>
                <nav>Navigation</nav>
                <main>
                    <h1>Main Title</h1>
                    <p>This is a paragraph with important content.</p>
                    <p>Another paragraph.</p>
                </main>
                <footer>Footer content</footer>
                <script>console.log('script');</script>
            </body>
            </html>
        "#;

        let result = extract_text_from_html(html).unwrap();
        assert!(result.contains("Main Title"));
        assert!(result.contains("This is a paragraph with important content."));
        assert!(result.contains("Another paragraph."));

        // Should not contain navigation, footer, or script content
        assert!(!result.contains("Navigation"));
        assert!(!result.contains("Footer content"));
        assert!(!result.contains("console.log"));
    }

    #[test]
    fn test_extract_text_from_html_fallback() {
        let html = r#"
            <html>
            <body>
                <h1>Title</h1>
                <p>Paragraph content.</p>
            </body>
            </html>
        "#;

        let result = extract_text_from_html(html).unwrap();
        assert!(result.contains("Title"));
        assert!(result.contains("Paragraph content."));
    }
}