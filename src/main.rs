use clap::Parser;
use colored::*;
use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use crate::args::Args;
mod args;
mod utils;

fn main() {
    let args:Args = args::Args::parse();

    let buf: Box<dyn BufRead> = match args.arquivo {
        Some(caminho) => {
            let arquivo = File::open(caminho).expect(&"Erro ao abrir o arquivo".red());
            Box::new(BufReader::new(arquivo))
        }
        None => Box::new(BufReader::new(std::io::stdin())),
    };

    let texto_input: String = args.texto.to_ascii_uppercase();
    let resultado: Vec<(usize, String)> = utils::processar_buffer(buf, &texto_input);
    utils::mostrar_resultado(resultado);
}
