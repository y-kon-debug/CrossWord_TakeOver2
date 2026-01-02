use clap::Parser;
use anyhow::Result;
use std::path::PathBuf;

mod extractor;
mod formatter;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[arg(help = "Input PDF file path")]
    input: PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Extract text from PDF
    let extracted_text = extractor::extract_pdf_text(&cli.input)?;

    // Format the text
    let formatted_text = formatter::format_text(&extracted_text);

    // Print to standard output
    print!("{}", formatted_text);

    Ok(())
}
