//! Servidor local do ARA 107: só 127.0.0.1:1070. `tratar` é função
//! pura (pedido HTTP em texto → resposta em texto), testável sem
//! socket; `servir` é o laço TCP que a usa.

use crate::json::{self, obj, txt, Json};
use crate::nucleo;
use crate::web;
use std::io::{Read, Write};
use std::net::TcpListener;

fn resposta(status: &str, tipo: &str, corpo: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    )
}

fn json_resposta(status: &str, valor: Json) -> String {
    resposta(status, "application/json; charset=utf-8", &valor.para_texto())
}

fn erro(status: &str, mensagem: &str) -> String {
    json_resposta(
        status,
        obj(vec![("ok", Json::Bool(false)), ("erro", txt(mensagem))]),
    )
}

pub fn tratar(pedido: &str) -> String {
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/").split('?').next().unwrap_or("/");

    match (metodo, caminho) {
        ("GET", "/") => resposta("200 OK", "text/html; charset=utf-8", &web::pagina()),
        ("GET", "/api/health") => json_resposta(
            "200 OK",
            obj(vec![
                ("ok", Json::Bool(true)),
                ("agente", txt("ara107")),
                ("nome", txt("Git do Zero")),
                ("versao", txt(nucleo::VERSAO)),
                ("porta", json::num(nucleo::PORTA_PADRAO as usize)),
            ]),
        ),
        ("GET", "/api/demo") => {
            let Json::Objeto(mut pares) = nucleo::demo() else {
                unreachable!()
            };
            pares.insert(0, ("ok".into(), Json::Bool(true)));
            json_resposta("200 OK", Json::Objeto(pares))
        }
        ("POST", "/api/simular") => {
            let dados = match json::analisar(corpo) {
                Ok(d) => d,
                Err(e) => return erro("400 Bad Request", &format!("corpo não é JSON válido: {e}")),
            };
            let Some(acoes) = dados.get("acoes") else {
                return erro(
                    "400 Bad Request",
                    "informe \"acoes\": a lista de ações da simulação",
                );
            };
            match nucleo::executar_acoes(acoes) {
                Ok(Json::Objeto(mut pares)) => {
                    pares.insert(0, ("ok".into(), Json::Bool(true)));
                    json_resposta("200 OK", Json::Objeto(pares))
                }
                Ok(_) => erro("500 Internal Server Error", "erro interno"),
                Err(e) => erro("400 Bad Request", &e),
            }
        }
        (_, "/api/simular") => erro("405 Method Not Allowed", "use POST /api/simular"),
        _ => erro("404 Not Found", "rota não encontrada"),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 107 · Git do Zero em http://127.0.0.1:{porta}/ (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        let Ok(mut fluxo) = fluxo else { continue };
        let mut pedido = Vec::new();
        let mut buf = [0u8; 8192];
        // Lê até o fim dos cabeçalhos e depois o corpo (Content-Length).
        loop {
            match fluxo.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    pedido.extend_from_slice(&buf[..n]);
                    let texto = String::from_utf8_lossy(&pedido);
                    if let Some(fim) = texto.find("\r\n\r\n") {
                        let cabecalho = &texto[..fim];
                        let tamanho: usize = cabecalho
                            .lines()
                            .find_map(|l| {
                                let (k, v) = l.split_once(':')?;
                                if k.trim().eq_ignore_ascii_case("content-length") {
                                    v.trim().parse().ok()
                                } else {
                                    None
                                }
                            })
                            .unwrap_or(0);
                        if pedido.len() >= fim + 4 + tamanho {
                            break;
                        }
                    }
                    if pedido.len() > 1024 * 1024 {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let texto = String::from_utf8_lossy(&pedido).to_string();
        let _ = fluxo.write_all(tratar(&texto).as_bytes());
    }
    Ok(())
}
