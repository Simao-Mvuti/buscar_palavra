use clap::Parser;

#[derive(Parser)]
pub struct Args {
    #[arg(help = "Texto a ser procurado")]
    pub texto: String,
    pub arquivo: Option<String>,
}
