mod pdf;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
#[derive(Parser)]
#[command(name = "docforensics")]
#[command(about = "A CLI tool for document forensics and analysis", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Analyze {
        #[arg(value_name = "FILE")]
        path: PathBuf,

        #[arg(short, long, default_value = "text")]
        format: String,
    },
    
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Analyze { path, format } => {
            analyze_document(&path, &format)?;
            Ok(())
        }
    }
}

fn analyze_document(path: &PathBuf, format: &str) -> anyhow::Result<()> {
    let metadata = pdf::extract_metadata(path)?;

    match format {
        "json" => print_json(&metadata)?,
        _ => print_text(&metadata),
    }

    Ok(())
}

fn print_text(metadata: &pdf::PdfMetadata) {
    println!("PDF Document Analysis");
    println!("====================");
    println!();
    println!("PDF Version: {}", metadata.pdf_version);
    println!("Page Count: {}", metadata.page_count);
    println!();

    if metadata.title.is_some() || metadata.author.is_some() ||
        metadata.subject.is_some() || metadata.creator.is_some() {
        println!("Document Metadata:");
        println!("-----------------");

        if let Some(ref title) = metadata.title {
            println!("Title: {}", title);
        }
        if let Some(ref author) = metadata.author {
            println!("Author: {}", author);
        }
        if let Some(ref subject) = metadata.subject {
            println!("Subject: {}", subject);
        }
        if let Some(ref creator) = metadata.creator {
            println!("Creator: {}", creator);
        }
        if let Some(ref producer) = metadata.producer {
            println!("Producer: {}", producer);
        }
        if let Some(ref creation_date) = metadata.creation_date {
            println!("Creation Date: {}", creation_date);
        }
        if let Some(ref mod_date) = metadata.modification_date {
            println!("Modification Date: {}", mod_date);
        }
        if let Some(ref keywords) = metadata.keywords {
            println!("Keywords: {}", keywords);
        }
    } else {
        println!("No metadata found in document.");
    }
}

fn print_json(metadata: &pdf::PdfMetadata) -> anyhow::Result<()> {
    let map = metadata.to_hashmap();
    let json = serde_json::to_string_pretty(&map)?;
    println!("{}", json);
    Ok(())
}
