//! Command-line interface.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use velin::palette::Palette;

/// Turn a Markdown file into an elegant, LaTeX-style PDF.
#[derive(Parser)]
#[command(name = "velin", version)]
struct Cli {
    /// Markdown file to convert
    input: PathBuf,

    /// Output file (default: the input name with .pdf)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Colour palette: red (default), blue, green or violet
    #[arg(
        short = 'p',
        long,
        value_name = "NAME",
        value_parser = Palette::named,
        alias = "theme",
        short_alias = 't'
    )]
    palette: Option<Palette>,

    /// Write the intermediate Typst source instead of a PDF (for debugging)
    #[arg(long)]
    typst: bool,
}

fn run(cli: &Cli) -> anyhow::Result<()> {
    let extension = if cli.typst { "typ" } else { "pdf" };
    let output = cli.output.clone().unwrap_or_else(|| cli.input.with_extension(extension));
    anyhow::ensure!(output != cli.input, "the output would overwrite the input file");

    let palette = cli.palette.clone().unwrap_or_default();

    if cli.typst {
        std::fs::write(&output, velin::typst_source(&cli.input, &palette)?)?;
        println!("wrote {}", output.display());
        return Ok(());
    }
    let report = velin::build(&cli.input, &output, &palette)?;
    for warning in &report.warnings {
        eprintln!("warning: {warning}");
    }
    let pages = if report.pages == 1 { "page" } else { "pages" };
    println!("wrote {} ({} {pages})", output.display(), report.pages);
    Ok(())
}

fn main() -> ExitCode {
    match run(&Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
