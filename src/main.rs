use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

fn help(erro: String) {
    println!("Uso: programa <Texto> <Arquivo>");
    println!("{:?}", erro);
}

fn main() {
    let args = env::args().collect::<Vec<String>>();

    let texto_input = match args.get(1) {
        Some(argumento) => argumento.to_ascii_uppercase(),
        None => {
            help(String::from("O texto é obrigatório"));
            return;
        }
    };

    let arquivo_input = match args.get(2) {
        Some(argumento) => argumento,
        None => {
            help(String::from("O Arquivo é obrigatório"));
            return;
        }
    };

    if texto_input.is_empty() {
        help(String::from("Texto Vázio"));
        return;
    }

    let arquivo_path = Path::new(&arquivo_input);

    let arquivo = match File::open(arquivo_path) {
        Ok(file) => file,
        Err(..) => {
            help(String::from("Erro ao abri o arquivo"));
            return;
        }
    };

    let buf = BufReader::new(arquivo);

    let linhas_filtradas = BufRead::lines(buf)
        .enumerate()
        .filter_map(|(_index, resultado)| match resultado {
            Ok(linha) => Some((_index, linha.to_uppercase())),
            Err(_) => None,
        })
        .filter(|(_index, linha)| {
            linha.contains(&texto_input)
           
        });

    for (index, linha) in linhas_filtradas {
        println!("Linha {}: {}", index + 1, linha);
    }
}
