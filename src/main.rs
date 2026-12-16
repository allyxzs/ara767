//! CLI do ARA 767 · Rollback Automático:
//! demo, avaliar, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara767::exemplo::relatorio_demo;
use ara767::grafico::grafico_svg;
use ara767::json::{analisar_json, relatorio_json};
use ara767::nucleo::{avaliar, ler_entrada, relatorio_texto, Relatorio};
use ara767::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 767 · Rollback Automático — deploy ruim desfeito sozinho
Monitora erro %, p95 e saturação janela a janela pós-deploy; se os limites
estourarem de forma sustentada (ou catastrófica de uma vez), puxa a corda
reserva: decisão de rollback, impacto estimado e plano de retorno pronto.

Uso:
  ara767 demo                          avalia o deploy de demonstração embutido
  ara767 avaliar <deploy.json>         avalia um arquivo de deploy local
  ara767 avaliar <deploy.json> --json  relatório em JSON
  ara767 grafico [caminho]             gera o SVG da queda (padrão: assets/grafico.svg)
  ara767 serve [porta]                 corda reserva em http://127.0.0.1:7670/
  ara767 --version                     versão
  ara767 --help                        esta ajuda

Exemplos:
  ara767 avaliar exemplo/deploy.json
  ara767 avaliar exemplo/deploy.json --json

`avaliar` sai com código 2 quando a decisão é rollback (útil em CI local).
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn mostrar(r: &Relatorio, json: bool) -> ExitCode {
    if json {
        println!("{}", relatorio_json(r));
    } else {
        println!("ARA 767 · Rollback Automático");
        print!("{}", relatorio_texto(r));
    }
    if r.decisao == "rollback" {
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            let r = relatorio_demo();
            // A demo é uma simulação: sai 0 mesmo decidindo rollback.
            println!("ARA 767 · Rollback Automático — salto de demonstração");
            print!("{}", relatorio_texto(&r));
            ExitCode::SUCCESS
        }
        "avaliar" => {
            let json = args.iter().any(|a| a == "--json");
            let Some(caminho) = args.get(1).filter(|a| !a.starts_with("--")) else {
                eprintln!("uso: ara767 avaliar <deploy.json> [--json]");
                return ExitCode::FAILURE;
            };
            match std::fs::read_to_string(caminho) {
                Ok(texto) => match analisar_json(&texto).and_then(|v| ler_entrada(&v)) {
                    Ok(entrada) => mostrar(&avaliar(&entrada), json),
                    Err(e) => {
                        eprintln!("deploy inválido em {caminho}: {e}");
                        ExitCode::FAILURE
                    }
                },
                Err(e) => {
                    eprintln!("não consegui ler {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico da queda escrito em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args
                .get(1)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara767 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}
