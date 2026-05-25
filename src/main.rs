use colored::*;
use indicatif::ProgressBar;
use std::fs::File;
use std::io::{BufRead};
use std::io::{BufReader};
use clap::Parser;
mod args;

fn main() {
    let args = args::Ars::parse();

    let buf: Box<dyn BufRead> = match args.arquivo {
    Some(caminho) => {
        let arquivo = File::open(caminho).expect(&"Erro ao abrir o arquivo".red());
        Box::new(BufReader::new(arquivo))
    }
    None => {
        Box::new(BufReader::new(std::io::stdin()))
    }
};

    let texto_input = args.texto.to_ascii_uppercase();

    let resultado = processar_buffer(buf, &texto_input);
    mostrar_resultado(resultado);
}

fn mostrar_resultado(resultado: Vec<(usize, String)>) {
    if resultado.is_empty() {
        println!("{}", "Nenhum resultado encontrado para a busca.".yellow());
        return;
    }

    let barra = ProgressBar::new_spinner();

    for (index, linha) in resultado {
        barra.tick();
        barra.println(format!("Linha {}: {}", index + 1, linha.green()));
    }
    barra.finish_and_clear();
}

fn processar_buffer(buf: Box<dyn BufRead>, texto_input: &str) -> Vec<(usize, String)> {
    buf.lines() 
        .enumerate()
        .filter_map(|(index, resultado)| match resultado {
            Ok(linha) => Some((index, linha.to_uppercase())),
            Err(_) => None,
        })
        .filter(|(_index, linha)| linha.contains(texto_input))
        .collect() 
}