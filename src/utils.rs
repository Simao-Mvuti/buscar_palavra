use indicatif::ProgressBar;
use std::io::BufRead;
use colored::*;


pub fn processar_buffer(buf: Box<dyn BufRead>, texto_input: &str) -> Vec<(usize, String)> {
    buf.lines()
        .enumerate()
        .filter_map(|(index, resultado)| match resultado {
            Ok(linha) => Some((index, linha.to_uppercase())),
            Err(_) => None,
        })
        .filter(|(_index, linha)| linha.contains(texto_input))
        .collect()
}

pub fn mostrar_resultado(resultado: Vec<(usize, String)>) {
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
