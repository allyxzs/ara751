//! CLI do ARA 751 · Qualidade de Testes:
//! demo, analisar, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara751::exemplo::boletim_demo;
use ara751::grafico::grafico_svg;
use ara751::json::boletim_json;
use ara751::nucleo::{avaliar, relatorio_texto, suite_de_json};
use ara751::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 751 · Qualidade de Testes — o boletim da sua suíte
Testes fracos, lentos e redundantes expostos à caneta vermelha: nota por
teste e por disciplina (Assertividade, Velocidade, Unicidade, Cobertura,
Estabilidade), média final, carimbo e recomendações. 100% local.

Uso:
  ara751 demo                          boletim da suíte de demonstração embutida
  ara751 analisar <suite.json>         lança as notas de uma suíte em JSON
  ara751 analisar <suite.json> --json  boletim em JSON
  ara751 grafico [caminho]             gera o SVG do boletim (padrão: assets/grafico.svg)
  ara751 serve [porta]                 boletim interativo em http://127.0.0.1:7510/
  ara751 --version                     versão
  ara751 --help                        esta ajuda

Formato da suíte (veja exemplo/suite.json):
  {\"suite\": \"loja\", \"data_referencia\": \"2026-12-16\", \"testes\": [
    {\"nome\": \"soma_itens\", \"arquivo\": \"tests/carrinho.rs\",
     \"duracao_ms\": 42, \"asserts\": 5, \"ramos_cobertos\": 18,
     \"ramos_total\": 20, \"flaky\": false, \"assinatura\": \"carrinho soma\"}]}

`analisar` sai com código 1 se o carimbo for REPROVADO (útil em CI local).
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            let b = boletim_demo();
            println!("ARA 751 · Qualidade de Testes — boletim de demonstração");
            print!("{}", relatorio_texto(&b, "exemplo/suite.json (embutida)"));
            ExitCode::SUCCESS
        }
        "analisar" => analisar_cli(&args[1..]),
        "grafico" => {
            let caminho = args
                .get(1)
                .cloned()
                .unwrap_or_else(|| "assets/grafico.svg".to_string());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("boletim em SVG escrito em {caminho}");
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
            println!("ara751 {VERSAO}");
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

fn analisar_cli(args: &[String]) -> ExitCode {
    let Some(caminho) = args.first() else {
        eprintln!("uso: ara751 analisar <suite.json> [--json]");
        return ExitCode::FAILURE;
    };
    let json = args.iter().any(|a| a == "--json");
    match std::fs::read_to_string(caminho) {
        Ok(texto) => match suite_de_json(&texto) {
            Ok(suite) => {
                let b = avaliar(&suite);
                if json {
                    println!("{}", boletim_json(&b));
                } else {
                    println!("ARA 751 · Qualidade de Testes");
                    print!("{}", relatorio_texto(&b, caminho));
                }
                if b.carimbo == "REPROVADO" {
                    ExitCode::FAILURE
                } else {
                    ExitCode::SUCCESS
                }
            }
            Err(e) => {
                eprintln!("não consegui ler a suíte de {caminho}: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("não consegui ler {caminho}: {e}");
            ExitCode::FAILURE
        }
    }
}
