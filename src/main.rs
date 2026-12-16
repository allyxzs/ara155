use ara155::{grafico, json, nucleo, web};
use std::process::ExitCode;

const AJUDA: &str = "ARA 155 Espanhol Essencial — primeiras frases e falsos amigos.

Uso: ara155 <comando> [opções]
  demo                    demonstração offline determinística
  frases                  as 12 primeiras frases
  falsos [TERMO]          falsos amigos (busca sem acento)
  quiz ARQUIVO.json       corrige respostas {\"respostas\": {\"1\": \"grávida\"}}
  grafico [ARQUIVO]       gera o gráfico SVG (padrão assets/grafico.svg)
  serve [--porta 1550]    interface web em 127.0.0.1:1550
  --version / --help
Tudo local e offline; nenhum dado sai da máquina.";

fn executar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match cmd {
        "--help" | "-h" | "help" => println!("{AJUDA}"),
        "--version" | "version" => println!("ara155 {}", nucleo::VERSAO),
        "demo" => println!("{}", nucleo::demo_json()),
        "frases" => {
            let itens: Vec<String> = nucleo::FRASES.iter().map(nucleo::frase_json).collect();
            println!("{{\"frases\":[{}]}}", itens.join(","));
        }
        "falsos" => {
            let termo = args.get(1).map(|s| s.as_str()).unwrap_or("");
            let itens: Vec<String> = nucleo::buscar_falso(termo).iter()
                .map(|f| nucleo::falso_json(f)).collect();
            println!("{{\"falsos_amigos\":[{}]}}", itens.join(","));
        }
        "quiz" => {
            let caminho = args.get(1).ok_or("uso: ara155 quiz ARQUIVO.json")?;
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))?;
            let respostas = json::extrair_respostas(&texto)?;
            println!("{}", nucleo::resultado_json(&nucleo::corrigir(&respostas, 8)?));
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(caminho).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(caminho, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {caminho}");
        }
        "serve" => {
            let mut porta = nucleo::PORTA;
            let mut i = 1;
            while i < args.len() {
                if args[i] == "--porta" {
                    porta = args.get(i + 1).and_then(|v| v.parse().ok())
                        .ok_or("--porta precisa de um número")?;
                    i += 2;
                } else { return Err(format!("opção desconhecida: {}", args[i])); }
            }
            web::servir(porta).map_err(|e| e.to_string())?;
        }
        outro => return Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
    Ok(())
}
fn main() -> ExitCode {
    match executar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("erro: {e}"); ExitCode::FAILURE }
    }
}
