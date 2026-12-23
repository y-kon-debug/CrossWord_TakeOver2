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

    // Scrapbox（Cosense）のページは本文が画面描画用のスクリプトで組み立てられ、
    // HTML には非表示の <div> の並びとしてしか入っていないため、通常の本文抽出では拾えない。
    // 公開プロジェクトなら公式の「本文テキスト API」で行単位の本文が取れるので、そちらを使う。
    if let Some(api_url) = scrapbox_text_api_url(&parsed_url) {
        let raw = fetch_html_content(api_url.as_str())
            .await
            .map_err(|e| anyhow!("Scrapboxのページを読めません（非公開プロジェクトか、ページ名が違う可能性があります）: {}", e))?;
        let text = scrapbox_text_to_plain(&raw);
        if text.trim().is_empty() {
            return Err(anyhow!("Scrapboxのページに本文がありません: {}", url));
        }
        return Ok(format_text(&text));
    }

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

/// Scrapbox のページURL（https://scrapbox.io/<プロジェクト>/<ページ名>）なら、
/// その本文テキストAPIのURLを返す。それ以外は None。
fn scrapbox_text_api_url(url: &Url) -> Option<Url> {
    if url.host_str() != Some("scrapbox.io") {
        return None;
    }
    let segments: Vec<&str> = url.path_segments()?.filter(|s| !s.is_empty()).collect();
    // プロジェクトのトップ（ページ名なし）や API・添付ファイルのURLは対象外
    if segments.len() != 2 || matches!(segments[0], "api" | "files" | "projects") {
        return None;
    }
    // path_segments はパーセントエンコードされたままなので、そのまま組み立てられる
    Url::parse(&format!(
        "https://scrapbox.io/api/pages/{}/{}/text",
        segments[0], segments[1]
    ))
    .ok()
}

/// Scrapbox の記法を取り除いて、文章として読めるテキストにする。
/// - 行頭のインデント（箇条書きの階層）を外す
/// - `[https://…png]` のような画像・URLだけの括弧や、裸のURLを消す
/// - `[* 太字]` `[リンク]` `[説明 https://…]` は中の文字だけ残す
/// - `#タグ` は # を外して語として残す
/// - 1行が1つの文になるよう、句読点で終わらない行には「。」を付ける
///   （後段で改行が消されるため、付けないと「自然言語処理知識表現…」のように語がつながる）
pub(crate) fn scrapbox_text_to_plain(raw: &str) -> String {
    use regex::Regex;
    let bracket = Regex::new(r"\[([^\[\]]*)\]").unwrap();
    let decoration = Regex::new(r"^(?:[\*\-/_!]+|\$)\s+").unwrap();
    let url = Regex::new(r"https?://\S+").unwrap();
    let tag = Regex::new(r"(^|\s)#(\S+)").unwrap();
    let sentence_end = ['。', '．', '.', '！', '？', '!', '?', '」', '』'];

    let mut out = Vec::new();
    let mut in_block = false;
    let mut block_indent = 0usize;
    for line in raw.lines() {
        let indent = line.chars().take_while(|c| c.is_whitespace()).count();
        let body = line.trim();

        // コードブロック・表（code:… / table:…）は、その下の一段深い行ごと飛ばす
        if in_block {
            if !body.is_empty() && indent > block_indent {
                continue;
            }
            in_block = false;
        }
        if body.starts_with("code:") || body.starts_with("table:") {
            in_block = true;
            block_indent = indent;
            continue;
        }

        // 括弧記法を内側から順にほどく（入れ子に対応するため繰り返す）
        let mut text = body.to_string();
        loop {
            let next = bracket
                .replace_all(&text, |c: &regex::Captures| {
                    let inner = decoration.replace(&c[1], "");
                    url.replace_all(&inner, "").trim().to_string()
                })
                .to_string();
            if next == text {
                break;
            }
            text = next;
        }
        let text = url.replace_all(&text, "");
        let text = tag.replace_all(&text, "$1$2");
        let text = text.trim();
        if text.is_empty() {
            continue;
        }

        let mut sentence = text.to_string();
        if !sentence.ends_with(sentence_end) {
            sentence.push('。');
        }
        out.push(sentence);
    }
    out.join("\n")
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

    // 抽出対象は段落・見出し・リスト項目・表セルなどの「本文を構成する末端要素」に限定する。
    // div/span/a のようなコンテナ/インライン要素も対象に含めると、
    // (1) 内部のp/liなどと文章が二重に抽出される
    // (2) <style>/<script>/<nav>などの除外対象タグが入れ子になっていても、
    //     親要素の.text()がその子孫テキストまで拾ってしまい、CSSやJSのコードや
    //     ナビゲーションの文言がそのまま本文に混入する
    // という問題が起きるため、本文を直接構成する要素だけを対象にする。
    let text_selectors = ["p", "h1", "h2", "h3", "h4", "h5", "h6", "li", "blockquote", "td", "th", "dd", "dt", "figcaption"];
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
                if text.is_empty() {
                    continue;
                }

                // 本文らしさフィルタ（リンク密度・最小文字数）で
                // ナビ・関連リンク・ラベルなどの非本文ブロックを構造的に除外する
                if !is_valid_body_block(&elem, &text) {
                    continue;
                }

                text_parts.push(text);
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

const EXCLUDE_TAGS: [&str; 13] = [
    "script", "style", "nav", "header", "footer", "aside", "noscript",
    "iframe", "object", "embed", "applet", "canvas", "svg",
];

const EXCLUDE_CLASSES: [&str; 28] = [
    "navigation", "nav", "menu", "sidebar", "advertisement", "ads",
    "social-share", "comments", "comment", "metadata", "meta",
    "css", "javascript", "js", "style-block", "inline-style",
    // 出典・脚注・関連リンクなど、本文の主旨とは関係のない定型ブロック
    // （Wikipediaなどの百科事典系サイトで特に多く見られる）
    "reference", "citation", "navbox", "infobox", "thumb",
    "mw-editsection", "noprint", "hatnote", "catlinks",
    "vector-toc", "mw-cite-backlink", "footnote",
];

// ── 本文抽出の詳細設定（ここを調整すれば本文抽出の厳しさが変わる）──────────
/// ブロック内のリンク文字比率がこれを超えたら「本文でない」として除外する。
/// 0.4 = 4割以上がリンク文字なら捨てる。ナビ・関連記事・タグ一覧の排除に効く。
const MAX_LINK_DENSITY: f64 = 0.4;
/// この文字数未満のブロックは本文とみなさず除外する（見出しは例外的に残す）。
/// ボタン名・ラベル・「もっと見る」などの短い非本文断片の除去が狙い。
const MIN_BLOCK_CHARS: usize = 20;
// ────────────────────────────────────────────────────────────────────

/// 要素のリンク密度（<a>タグ内の文字数 / 要素全体の文字数）を返す。
/// ナビゲーションや関連リンク集はこの値が高くなる。
fn link_density(element: &scraper::ElementRef) -> f64 {
    let total: usize = element.text().map(|t| t.chars().count()).sum();
    if total == 0 {
        return 0.0;
    }
    let link_chars: usize = match Selector::parse("a") {
        Ok(selector) => element
            .select(&selector)
            .flat_map(|a| a.text())
            .map(|t| t.chars().count())
            .sum(),
        Err(_) => 0,
    };
    link_chars as f64 / total as f64
}

/// ブロックが本文として妥当かを判定する（リンク密度・最小文字数）。
fn is_valid_body_block(element: &scraper::ElementRef, text: &str) -> bool {
    // 見出しは短くても本文構造上重要なので、文字数の足切りから除外する
    let tag = element.value().name();
    let is_heading = matches!(tag, "h1" | "h2" | "h3" | "h4" | "h5" | "h6");
    if !is_heading && text.chars().count() < MIN_BLOCK_CHARS {
        return false;
    }
    // リンク密度が高いブロック（ナビ・リンク集）は本文でないとみなす
    if link_density(element) > MAX_LINK_DENSITY {
        return false;
    }
    true
}

/// 要素自身が除外対象かどうかを判定する（祖先要素は見ない）。
fn is_element_excluded_by_self(element: &scraper::ElementRef) -> bool {
    // Check current element
    let tag_name = element.value().name();
    if EXCLUDE_TAGS.contains(&tag_name) {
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
        let class_attr_lower = class_attr.to_lowercase();
        for exclude_class in &EXCLUDE_CLASSES {
            if class_attr_lower.contains(exclude_class) {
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

    // Skip elements with inline styles (covers both generic inline styling
    // and explicit display:none / hidden elements)
    if element.value().attr("style").is_some() {
        return true;
    }

    false
}

/// 要素自身、またはその祖先要素のいずれかが除外対象かどうかを判定する。
/// 祖先のチェックを行うのは、例えば <nav><div><p>...</p></div></nav> のように
/// 除外対象タグの内部に本文選択用セレクタにマッチする要素がネストしている場合、
/// 要素自身だけを見ても除外対象だと判定できないため。
fn should_skip_element(element: &scraper::ElementRef) -> bool {
    if is_element_excluded_by_self(element) {
        return true;
    }

    element
        .ancestors()
        .filter_map(scraper::ElementRef::wrap)
        .any(|ancestor| is_element_excluded_by_self(&ancestor))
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
                    <p>This is a paragraph with important content that is clearly long enough.</p>
                    <p>Another sufficiently long paragraph of real body text goes here.</p>
                    <p>Read more</p>
                    <ul>
                        <li><a href="/a">Related link one</a></li>
                        <li><a href="/b">Related link two</a></li>
                    </ul>
                </main>
                <footer>Footer content</footer>
                <script>console.log('script');</script>
            </body>
            </html>
        "#;

        let result = extract_text_from_html(html).unwrap();
        // 見出しと十分な長さの本文段落は抽出される
        assert!(result.contains("Main Title"));
        assert!(result.contains("This is a paragraph with important content that is clearly long enough."));
        assert!(result.contains("Another sufficiently long paragraph of real body text goes here."));

        // ナビ・フッター・スクリプトは除外される
        assert!(!result.contains("Navigation"));
        assert!(!result.contains("Footer content"));
        assert!(!result.contains("console.log"));

        // MIN_BLOCK_CHARS未満の短い断片は除外される
        assert!(!result.contains("Read more"));
        // リンク密度が高いブロック（関連リンク集）は除外される
        assert!(!result.contains("Related link"));
    }

    #[test]
    fn scrapbox_page_urls_map_to_text_api() {
        let page = validate_url(
            "https://scrapbox.io/BasicAI2026/%E4%BA%BA%E5%B7%A5%E7%9F%A5%E8%83%BD%E3%81%A8%E3%81%AF%E4%BD%95%E3%81%8B%EF%BC%9F",
        )
        .unwrap();
        assert_eq!(
            scrapbox_text_api_url(&page).unwrap().as_str(),
            "https://scrapbox.io/api/pages/BasicAI2026/%E4%BA%BA%E5%B7%A5%E7%9F%A5%E8%83%BD%E3%81%A8%E3%81%AF%E4%BD%95%E3%81%8B%EF%BC%9F/text"
        );
        // 日本語のまま貼られたURLも同じ扱い（Url がエンコードする）
        let raw = validate_url("https://scrapbox.io/BasicAI2026/人工知能とは何か？").unwrap();
        assert_eq!(scrapbox_text_api_url(&raw), scrapbox_text_api_url(&page));

        // プロジェクトのトップ・API・ほかのサイトは対象外
        assert!(scrapbox_text_api_url(&validate_url("https://scrapbox.io/BasicAI2026/").unwrap()).is_none());
        assert!(scrapbox_text_api_url(&validate_url("https://scrapbox.io/api/pages/x").unwrap()).is_none());
        assert!(scrapbox_text_api_url(&validate_url("https://example.com/a/b").unwrap()).is_none());
    }

    #[test]
    fn scrapbox_notation_becomes_plain_sentences() {
        let raw = "人工知能とは何か？\n\
            \t人工知能\n\
            \t\t[https://scrapbox.io/files/abc.png]\n\
            \t\tAlan Turing: Computing machinery https://philpapers.org/rec/TURCMA\n\
            \t\t[* 模倣ゲーム]：人と対話して見分けがつかない\n\
            \t\t[ヘブ則 https://bsd.neuroinf.jp/wiki/ヘブ則]\n\
            \t\t#機械学習 と [[強化学習]]\n\
            \tcode:example.py\n\
            \t\tprint('skip me')\n\
            \t自然言語処理\n\
            \n";
        let text = scrapbox_text_to_plain(raw);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines,
            vec![
                "人工知能とは何か？",
                "人工知能。",
                "Alan Turing: Computing machinery。",
                "模倣ゲーム：人と対話して見分けがつかない。",
                "ヘブ則。",
                "機械学習 と 強化学習。",
                "自然言語処理。",
            ]
        );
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