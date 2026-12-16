//! ARA 107 Git do Zero (CLI + servidor local 127.0.0.1:1070).

use ara107::{grafico, json, nucleo, servidor};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 107 Git do Zero — versionamento essencial para quem está começando.

Um repositório Git simulado em memória: commits que guardam fotos dos
arquivos, área de preparo (add), branches como linhas do tempo
paralelas, checkout que remonta a mesa e merge que junta tudo —
com detecção de conflito. Nada toca o Git de verdade nem o disco.

Uso: ara107 <comando> [opções]

Comandos:
  demo                          história de demonstração offline
  demo --json                   a mesma demo em JSON
  executar ARQUIVO.json         roda a lista {\"acoes\": [...]} do arquivo
  executar ARQUIVO.json --json  idem, em JSON
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             grafo web em 127.0.0.1:1070
  --version / --help

Ações aceitas: escrever, apagar, add, commit, branch, checkout, merge.
";

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str());
    match comando {
        None | Some("help") | Some("--help") | Some("-h") => {
            print!("{AJUDA}");
            Ok(())
        }
        Some("--version") | Some("version") => {
            println!("ara107 {}", nucleo::VERSAO);
            Ok(())
        }
        Some("demo") => {
            if args.iter().any(|a| a == "--json") {
                println!("{}", nucleo::demo().para_texto_bonito());
            } else {
                print!("{}", nucleo::relatorio_demo());
            }
            Ok(())
        }
        Some("executar") => {
            let caminho = args
                .get(1)
                .ok_or("uso: executar ARQUIVO.json [--json]")?;
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))?;
            let dados = json::analisar(&texto)?;
            let acoes = dados
                .get("acoes")
                .ok_or("o JSON precisa ter a chave \"acoes\"")?;
            let resultado = nucleo::executar_acoes(acoes)?;
            if args.iter().any(|a| a == "--json") {
                println!("{}", resultado.para_texto_bonito());
            } else {
                print!(
                    "{}",
                    nucleo::relatorio(&resultado, &format!("ARA 107 · executando {caminho}"))
                );
            }
            Ok(())
        }
        Some("grafico") => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::gerar()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        Some("serve") => {
            let porta: u16 = match opcao(args, "--porta") {
                Some(p) => p.parse().map_err(|_| format!("porta inválida: {p}"))?,
                None => nucleo::PORTA_PADRAO,
            };
            servidor::servir(porta).map_err(|e| e.to_string())
        }
        Some(outro) => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
