use ara1959::grafico::grafico_svg;
use ara1959::nucleo;
use ara1959::web;
use std::process::exit;

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" {
            match raw.get(i + 1).map(|s| s.as_str()) {
                Some("en") | Some("pt") | Some("es") => i += 2,
                _ => { eprintln!("error: --lang must be en|pt|es"); exit(2); }
            }
        } else { args.push(raw[i].clone()); i += 1; }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1959 1.0.0"),
            "demo" => println!("{}", nucleo::demo_result()?),
            "protein" => {
                let path = args.get(1).ok_or("usage: ara1959 protein <file.json>")?;
                let src = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
                println!("{}", nucleo::run_json(&src)?);
            }
            "grafico" => {
                let path = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
                std::fs::write(path, grafico_svg()).map_err(|e| e.to_string())?;
                println!("{}", path);
            }
            "serve" => web::serve().map_err(|e| e.to_string())?,
            _ => {
                eprintln!("usage: ara1959 demo|protein <file.json>|grafico [path]|serve|--version [--lang en|pt|es]");
                exit(2);
            }
        }
        Ok(())
    })();
    if let Err(e) = result { eprintln!("error: {}", e); exit(1); }
}
