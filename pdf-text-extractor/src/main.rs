use clap::Parser;
use anyhow::Result;
use vibrato::Dictionary;
use std::{fs::File, io::Read, path::PathBuf};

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

    // #[arg(short, long, help = "Path to dictionary file", default_value = "./dict/unidic-cwj-3_1_1/system.dic")]
    // dict: PathBuf,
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

    // Extract text from PDF
    // let extracted_text = extractor::extract_pdf_text(&cli.input)?;
    let mut f = File::open("./sample/midpr.txt")?;
    let mut extracted_text = String::new();
    let _ = f.read_to_string(&mut extracted_text);

    let final_text = if cli.full_text {
        // Format the text normally
        formatter::format_text(&extracted_text)
    } else {
        // println!("Loading dictionary...");
        // let base_path = "./dict/unidic-cwj-202302_full/";
        // let dict = vibrato::SystemDictionaryBuilder::from_readers(
        //     File::open(base_path.to_string() + "lex.csv")?,
        //     File::open(base_path.to_string() + "matrix.def")?,
        //     File::open(base_path.to_string() + "char.def")?,
        //     File::open(base_path.to_string() + "unk.def")?
        // )?;

        let file = File::open("./dict/unidic-cwj-3_1_1/system.dic.zst")?;
        let reader = zstd::Decoder::new(file)?;
        let dict = Dictionary::read(reader)?;

        let analyzer = morphological_analyzer::MorphologicalAnalyzer::new(dict);

        // Format the text first for better analysis
        let formatted_text = formatter::format_text(&extracted_text);

        // Extract nouns
        let nouns = analyzer.extract_nouns(&formatted_text)?;

        // println!("Found {} unique nouns", nouns.len());

        // Join nouns with newlines
        nouns.join("\n")
    };

    // Write to output file
    std::fs::write(&output_path, final_text)?;

    // println!("Text extraction completed successfully!");
    

    Ok(())
}
