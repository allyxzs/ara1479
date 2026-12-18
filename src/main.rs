use std::process::exit;
use ara1479::json::all_f64;
use ara1479::nucleo::{analyze, demo_json, grafico_svg};

fn main() {
    let args: Vec<String> = std::env::args().skip(1)
        .filter(|a| !a.starts_with("--lang")).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" => println!("ara1479 1.0.0"),
        "demo" => println!("{}", demo_json()),
        "analyze" => {
            let path = args.get(1).unwrap_or_else(|| { eprintln!("usage: analyze <file.json>"); exit(2) });
            let text = std::fs::read_to_string(path).unwrap_or_else(|e| { eprintln!("{}", e); exit(2) });
            let m1s = all_f64(&text, "m1");
            let m2s = all_f64(&text, "m2");
            let ds = all_f64(&text, "distance_mpc");
            let items: Vec<String> = m1s.iter().enumerate()
                .map(|(i, m1)| analyze(*m1, *m2s.get(i).unwrap_or(&29.0),
                                        *ds.get(i).unwrap_or(&410.0)))
                .collect();
            println!("{{\"events\":[{}]}}", items.join(","));
        }
        "grafico" => {
            let path = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(path, grafico_svg()).expect("write grafico");
            println!("{}", path);
        }
        "serve" => ara1479::web::serve(),
        _ => { eprintln!("usage: demo | analyze <file.json> | grafico [path] | serve | --version"); exit(2) }
    }
}
