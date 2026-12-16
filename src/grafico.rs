//! assets/grafico.svg gerado pelo próprio código: commits por
//! branch na história da demo, grafite com vermelho neon.
//! Determinístico byte a byte.

use crate::nucleo;
use std::collections::BTreeMap;

pub fn gerar() -> String {
    let demo = nucleo::demo();
    let mut por_branch: BTreeMap<String, usize> = BTreeMap::new();
    if let Some(commits) = demo
        .get("grafo")
        .and_then(|g| g.get("commits"))
        .and_then(|c| c.lista())
    {
        for c in commits {
            if let Some(b) = c.get("branch").and_then(|v| v.texto()) {
                *por_branch.entry(b.to_string()).or_default() += 1;
            }
        }
    }
    // main primeiro, o resto em ordem alfabética.
    let mut itens: Vec<(String, usize)> = por_branch.into_iter().collect();
    itens.sort_by(|a, b| (a.0 != "main", &a.0).cmp(&(b.0 != "main", &b.0)));
    let total: usize = itens.iter().map(|(_, n)| n).sum();
    let maior = itens.iter().map(|(_, n)| *n).max().unwrap_or(1);
    let largura = 920;
    let altura = 120 + itens.len() * 44 + 46;
    let mut partes = vec![
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {largura} {altura}\" role=\"img\" aria-label=\"Commits por branch na demonstração\">"
        ),
        format!("<rect width=\"{largura}\" height=\"{altura}\" rx=\"18\" fill=\"#17181c\"/>"),
        "<text x=\"36\" y=\"46\" font-family=\"Verdana, sans-serif\" font-size=\"21\" font-weight=\"bold\" fill=\"#f3f4f6\">ARA 107 · A história da demo, branch a branch</text>".into(),
        format!(
            "<text x=\"36\" y=\"72\" font-family=\"Verdana, sans-serif\" font-size=\"13\" fill=\"#9ca3af\">{total} commits no total, incluindo o merge que junta as duas linhas (simulação local)</text>"
        ),
    ];
    for (i, (nome, n)) in itens.iter().enumerate() {
        let y = 104 + i * 44;
        let w = (560 * n / maior).max(16);
        let cor = if nome == "main" { "#f43f5e" } else { "#fb7185" };
        partes.push(format!(
            "<text x=\"36\" y=\"{}\" font-family=\"Verdana, sans-serif\" font-size=\"14\" fill=\"#e5e7eb\">{nome}</text>",
            y + 18
        ));
        partes.push(format!(
            "<rect x=\"220\" y=\"{y}\" width=\"{w}\" height=\"24\" rx=\"12\" fill=\"{cor}\"/>"
        ));
        partes.push(format!(
            "<text x=\"{}\" y=\"{}\" font-family=\"Verdana, sans-serif\" font-size=\"13\" fill=\"#fecdd3\">{n} commit(s)</text>",
            234 + w,
            y + 17
        ));
    }
    partes.push(format!(
        "<text x=\"36\" y=\"{}\" font-family=\"Verdana, sans-serif\" font-size=\"12\" fill=\"#6b7280\">commit é uma foto · branch é um ponteiro · merge junta duas linhas do tempo</text>",
        altura - 16
    ));
    partes.push("</svg>".into());
    partes.join("\n") + "\n"
}
