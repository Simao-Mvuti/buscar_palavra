use clap::Parser;

#[derive(Parser)]
pub struct Ars {
    #[arg(help = "Texto a ser procurado")]
    pub texto: String,
    pub arquivo: Option<String>,
}
