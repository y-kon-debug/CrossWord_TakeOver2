use clap::Parser;
use anyhow::Result;
use std::path::PathBuf;

mod extractor;
mod formatter;
mod morphological_analyzer;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[arg(help = "Input PDF file path")]
    input: PathBuf,

    #[arg(short, long, help = "Output text file path (optional, defaults to input filename with .txt extension)")]
    output: Option<PathBuf>,

    #[arg(long, help = "Extract full text instead of nouns only")]
    full_text: bool,

    #[arg(short, long, help = "Path to dictionary file", default_value = "./dict/unidic-cwj-3_1_1/system.dic")]
    dict: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Generate output path if not provided
    let output_path = match cli.output {
        Some(path) => path,
        None => {
            let mut path = cli.input.clone();
            if cli.full_text {
                path.set_extension("txt");
            } else {
                path.set_extension("nouns.txt");
            }
            path
        }
    };

    println!("Extracting text from: {}", cli.input.display());
    println!("Output file: {}", output_path.display());

    // Extract text from PDF
    let extracted_text = extractor::extract_pdf_text(&cli.input)?;

    let final_text = if cli.full_text {
        // Format the text normally
        formatter::format_text(&extracted_text)
    } else {
        println!("Performing morphological analysis to extract nouns...");

        // Create morphological analyzer
        let analyzer = morphological_analyzer::MorphologicalAnalyzer::new(&cli.dict)?;

        // Format the text first for better analysis
        let formatted_text = formatter::format_text(&extracted_text);

        // Extract nouns
        let nouns = analyzer.extract_nouns(&formatted_text)?;

        println!("Found {} unique nouns", nouns.len());

        // Join nouns with newlines
        nouns.join("\n")
    };

    // Write to output file
    std::fs::write(&output_path, final_text)?;

    println!("Text extraction completed successfully!");

    Ok(())
}
