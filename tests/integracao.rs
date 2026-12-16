use ara107::json::{self, Json};
use ara107::{grafico, nucleo, servidor};

fn acoes(texto: &str) -> Json {
    json::analisar(texto).expect("JSON de teste válido")
}

#[test]
fn primeiro_commit_guarda_a_foto() {
    let r = nucleo::executar_acoes(&acoes(
        r#"[
          {"tipo":"escrever","arquivo":"ola.txt","conteudo":"olá\n"},
          {"tipo":"add","arquivo":"ola.txt"},
          {"tipo":"commit","mensagem":"primeiro"}
        ]"#,
    ))
    .unwrap();
    assert_eq!(r.get("total_commits").unwrap().para_texto(), "1");
    assert_eq!(r.get("total_branches").unwrap().para_texto(), "1");
    let log = r.get("log").unwrap().lista().unwrap();
    assert_eq!(log[0].get("mensagem").unwrap().texto(), Some("primeiro"));
}

#[test]
fn commit_sem_add_explica_o_preparo() {
    let erro = nucleo::executar_acoes(&acoes(
        r#"[
          {"tipo":"escrever","arquivo":"ola.txt","conteudo":"olá\n"},
          {"tipo":"commit","mensagem":"cedo demais"}
        ]"#,
    ))
    .unwrap_err();
    assert!(erro.contains("add antes do commit"), "{erro}");
}

#[test]
fn branch_isola_e_checkout_remonta_a_mesa() {
    let r = nucleo::executar_acoes(&acoes(
        r#"[
          {"tipo":"escrever","arquivo":"a.txt","conteudo":"main\n"},
          {"tipo":"add","arquivo":"."},
          {"tipo":"commit","mensagem":"base"},
          {"tipo":"checkout","nome":"ideias","criar":true},
          {"tipo":"escrever","arquivo":"b.txt","conteudo":"ideia\n"},
          {"tipo":"add","arquivo":"."},
          {"tipo":"commit","mensagem":"na branch"},
          {"tipo":"checkout","nome":"main"}
        ]"#,
    ))
    .unwrap();
    let mesa = r
        .get("grafo")
        .unwrap()
        .get("arquivos_na_mesa")
        .unwrap()
        .lista()
        .unwrap();
    assert_eq!(mesa.len(), 1, "b.txt só existe na branch ideias");
    assert_eq!(r.get("total_commits").unwrap().para_texto(), "2");
}

#[test]
fn checkout_com_mesa_suja_e_recusado() {
    let erro = nucleo::executar_acoes(&acoes(
        r#"[
          {"tipo":"escrever","arquivo":"a.txt","conteudo":"1\n"},
          {"tipo":"add","arquivo":"."},
          {"tipo":"commit","mensagem":"base"},
          {"tipo":"branch","nome":"outra"},
          {"tipo":"escrever","arquivo":"a.txt","conteudo":"2\n"},
          {"tipo":"checkout","nome":"outra"}
        ]"#,
    ))
    .unwrap_err();
    assert!(erro.contains("não guardadas"), "{erro}");
}

#[test]
fn merge_de_tres_vias_junta_os_dois_lados() {
    let r = nucleo::executar_acoes(&nucleo::acoes_demo()).unwrap();
    assert_eq!(r.get("total_commits").unwrap().para_texto(), "5");
    assert_eq!(r.get("total_branches").unwrap().para_texto(), "2");
    let commits = r.get("grafo").unwrap().get("commits").unwrap().lista().unwrap();
    let merge = commits.last().unwrap();
    assert_eq!(merge.get("pais").unwrap().lista().unwrap().len(), 2);
    let mesa = r
        .get("grafo")
        .unwrap()
        .get("arquivos_na_mesa")
        .unwrap()
        .lista()
        .unwrap();
    assert_eq!(mesa.len(), 4, "README, receita, ideias e lista");
}

#[test]
fn merge_fast_forward_nao_cria_commit() {
    let r = nucleo::executar_acoes(&acoes(
        r#"[
          {"tipo":"escrever","arquivo":"a.txt","conteudo":"1\n"},
          {"tipo":"add","arquivo":"."},
          {"tipo":"commit","mensagem":"base"},
          {"tipo":"checkout","nome":"adiantada","criar":true},
          {"tipo":"escrever","arquivo":"b.txt","conteudo":"2\n"},
          {"tipo":"add","arquivo":"."},
          {"tipo":"commit","mensagem":"adiante"},
          {"tipo":"checkout","nome":"main"},
          {"tipo":"merge","nome":"adiantada"}
        ]"#,
    ))
    .unwrap();
    assert_eq!(r.get("total_commits").unwrap().para_texto(), "2");
    let eventos = r.get("eventos").unwrap().lista().unwrap();
    let ultimo = eventos.last().unwrap().get("descricao").unwrap().texto().unwrap();
    assert!(ultimo.contains("fast-forward"), "{ultimo}");
}

#[test]
fn conflito_de_merge_e_detectado_e_nada_e_juntado() {
    let erro = nucleo::executar_acoes(&acoes(
        r#"[
          {"tipo":"escrever","arquivo":"a.txt","conteudo":"base\n"},
          {"tipo":"add","arquivo":"."},
          {"tipo":"commit","mensagem":"base"},
          {"tipo":"checkout","nome":"outra","criar":true},
          {"tipo":"escrever","arquivo":"a.txt","conteudo":"versão da outra\n"},
          {"tipo":"add","arquivo":"."},
          {"tipo":"commit","mensagem":"mexi aqui"},
          {"tipo":"checkout","nome":"main"},
          {"tipo":"escrever","arquivo":"a.txt","conteudo":"versão da main\n"},
          {"tipo":"add","arquivo":"."},
          {"tipo":"commit","mensagem":"mexi também"},
          {"tipo":"merge","nome":"outra"}
        ]"#,
    ))
    .unwrap_err();
    assert!(erro.contains("conflito de merge em a.txt"), "{erro}");
}

#[test]
fn status_mostra_novos_modificados_e_preparados() {
    let r = nucleo::executar_acoes(&acoes(
        r#"[
          {"tipo":"escrever","arquivo":"a.txt","conteudo":"1\n"},
          {"tipo":"add","arquivo":"."},
          {"tipo":"commit","mensagem":"base"},
          {"tipo":"escrever","arquivo":"a.txt","conteudo":"2\n"},
          {"tipo":"escrever","arquivo":"novo.txt","conteudo":"oi\n"},
          {"tipo":"add","arquivo":"novo.txt"}
        ]"#,
    ))
    .unwrap();
    let status = r.get("status").unwrap();
    assert_eq!(status.get("modificados").unwrap().lista().unwrap().len(), 1);
    assert_eq!(status.get("novos").unwrap().lista().unwrap().len(), 1);
    assert_eq!(status.get("preparados").unwrap().lista().unwrap().len(), 1);
}

#[test]
fn nomes_estranhos_e_acoes_desconhecidas_sao_recusados() {
    assert!(nucleo::executar_acoes(&acoes(
        r#"[{"tipo":"escrever","arquivo":"pasta/ola.txt","conteudo":"x"}]"#
    ))
    .is_err());
    assert!(nucleo::executar_acoes(&acoes(r#"[{"tipo":"voar"}]"#)).is_err());
    assert!(nucleo::executar_acoes(&acoes(r#"{"tipo":"add"}"#)).is_err());
}

#[test]
fn demo_e_grafico_sao_deterministicos() {
    assert_eq!(nucleo::demo().para_texto(), nucleo::demo().para_texto());
    assert_eq!(grafico::gerar(), grafico::gerar());
    assert!(grafico::gerar().starts_with("<svg"));
    let relatorio = nucleo::relatorio_demo();
    assert!(relatorio.contains("ARA 107"));
    assert!(relatorio.contains("5 commits, 2 branches"));
}

#[test]
fn json_ida_e_volta_com_acentos_e_escapes() {
    let original = acoes(r#"{"texto":"olá \"mundo\"\nçã","lista":[1,true,null],"n":-2.5}"#);
    let volta = json::analisar(&original.para_texto()).unwrap();
    assert_eq!(original, volta);
    assert!(json::analisar("{quebrado").is_err());
    assert!(json::analisar("{} sobra").is_err());
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let health = servidor::tratar("GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"));
    assert!(health.contains("\"agente\":\"ara107\""));
    assert!(health.contains("\"porta\":1070"));

    let pagina = servidor::tratar("GET / HTTP/1.1\r\n\r\n");
    assert!(pagina.contains("Git do Zero"));
    assert!(pagina.contains("grafo"));

    let demo = servidor::tratar("GET /api/demo HTTP/1.1\r\n\r\n");
    assert!(demo.contains("\"total_commits\":5"));

    let corpo = r#"{"acoes":[{"tipo":"escrever","arquivo":"a.txt","conteudo":"oi\n"},{"tipo":"add","arquivo":"."},{"tipo":"commit","mensagem":"oi"}]}"#;
    let pedido = format!(
        "POST /api/simular HTTP/1.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = servidor::tratar(&pedido);
    assert!(resposta.contains("200 OK"), "{resposta}");
    assert!(resposta.contains("\"total_commits\":1"));

    let torto = servidor::tratar("POST /api/simular HTTP/1.1\r\n\r\n{\"acoes\":[{\"tipo\":\"voar\"}]}");
    assert!(torto.contains("400 Bad Request"));
    assert!(servidor::tratar("GET /nada HTTP/1.1\r\n\r\n").contains("404"));
    assert!(servidor::tratar("GET /api/simular HTTP/1.1\r\n\r\n").contains("405"));
}
