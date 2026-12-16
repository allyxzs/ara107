//! Interface do ARA 107: grafite escuro, vermelho neon, grafo de
//! commits como herói (desenhado em SVG a partir dos dados reais da
//! simulação) e cartões arredondados. Os botões acrescentam ações
//! (commit, branch, merge) e o servidor repete a história inteira —
//! sem estado guardado, sempre determinístico.

use crate::nucleo;

pub fn pagina() -> String {
    let dados = nucleo::demo().para_texto().replace('<', "\\u003c");
    PAGINA.replace("__DADOS__", &dados)
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 107 · Git do Zero</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; font-family:"Segoe UI", system-ui, sans-serif; color:#f3f4f6;
    background: radial-gradient(1000px 560px at 88% -10%, #3b0a16 0%, transparent 55%),
                radial-gradient(820px 500px at -10% 112%, #23242b 0%, transparent 55%),
                linear-gradient(165deg, #101116, #17181c 60%, #131419);
    min-height:100vh; padding:28px 20px 44px; }
  .wrap { max-width:1060px; margin:0 auto; }
  header { display:flex; flex-wrap:wrap; gap:14px; align-items:center; justify-content:space-between; }
  .marca { display:flex; gap:14px; align-items:center; }
  .logo { width:52px; height:52px; border-radius:15px; display:grid; place-items:center;
    background:#1f2026; border:1px solid #f43f5e66; box-shadow:0 0 22px #f43f5e33;
    font-size:24px; color:#fb7185; }
  h1 { margin:0; font-size:27px; }
  h1 .num { color:#fb7185; }
  .sub { margin:2px 0 0; color:#9ca3af; font-size:14px; }
  .selo { padding:7px 14px; border-radius:999px; font-size:12.5px; color:#fecdd3;
    background:#f43f5e14; border:1px solid #f43f5e44; }
  .vidro { background:linear-gradient(155deg, #ffffff10, #ffffff04);
    border:1px solid #f43f5e2b; border-radius:22px; backdrop-filter:blur(14px);
    box-shadow:0 18px 40px #00000066; }
  .heroi { margin-top:22px; padding:22px 22px 10px; }
  .heroi h2 { margin:0 0 4px; font-size:16px; color:#e5e7eb; }
  .heroi p { margin:0; color:#9ca3af; font-size:13.5px; }
  svg.grafo { width:100%; height:auto; display:block; }
  .fio { stroke:#f43f5e88; stroke-width:3; fill:none; }
  .fio.merge { stroke-dasharray:6 6; stroke:#fb7185aa; }
  .no circle { fill:#1f2026; stroke:#f43f5e; stroke-width:3; }
  .no.merge circle { fill:#f43f5e; stroke:#fecdd3; }
  .no text { fill:#e5e7eb; font-size:12.5px; text-anchor:middle; }
  .no .id { fill:#fb7185; font-family:ui-monospace, monospace; font-size:11.5px; }
  .rotulo-branch { font-size:12px; font-weight:700; }
  .controles { margin-top:16px; padding:18px 22px; display:flex; flex-wrap:wrap; gap:11px; align-items:center; }
  .controles .dica { width:100%; margin:0; color:#9ca3af; font-size:13.5px; }
  button.acao { padding:12px 22px; border-radius:999px; cursor:pointer; font-size:14.5px;
    font-weight:700; color:#fecdd3; background:#f43f5e18; border:1px solid #f43f5e66;
    transition:all .25s; }
  button.acao:hover:not(:disabled) { background:linear-gradient(120deg,#f43f5e,#fb7185);
    color:#1c050a; box-shadow:0 8px 24px #f43f5e55; }
  button.acao:disabled { opacity:.4; cursor:not-allowed; }
  button.fantasma { background:transparent; border-color:#4b5563; color:#d1d5db; }
  .erro { color:#fda4af; font-size:14px; width:100%; margin:0; display:none; }
  .numeros { margin-top:16px; display:grid; grid-template-columns:repeat(4,1fr); gap:14px; }
  @media (max-width:760px){ .numeros{grid-template-columns:repeat(2,1fr);} }
  .numero { padding:16px 20px; }
  .numero b { display:block; font-size:34px; line-height:1.05;
    background:linear-gradient(120deg,#fff1f2,#fb7185);
    -webkit-background-clip:text; background-clip:text; color:transparent; }
  .numero span { color:#9ca3af; font-size:12.5px; }
  .grade { margin-top:16px; display:grid; grid-template-columns:1.5fr 1fr; gap:16px; }
  @media (max-width:840px){ .grade{grid-template-columns:1fr;} }
  .cartao { padding:20px 22px; }
  .cartao h2 { margin:0 0 14px; font-size:15px; color:#e5e7eb; }
  .evento { padding:9px 0; border-bottom:1px dashed #f43f5e22; font-size:13.5px; }
  .evento:last-child { border-bottom:none; }
  .evento code { color:#fb7185; font-family:ui-monospace, monospace; font-size:13px; }
  .evento p { margin:3px 0 0; color:#9ca3af; line-height:1.45; }
  .log-item { display:flex; gap:10px; padding:8px 0; border-bottom:1px dashed #ffffff14;
    font-size:13.5px; align-items:baseline; }
  .log-item:last-child { border-bottom:none; }
  .log-item .id { color:#fb7185; font-family:ui-monospace, monospace; }
  .pilula { margin-left:auto; padding:2px 11px; border-radius:999px; font-size:11.5px;
    color:#fecdd3; background:#f43f5e1c; border:1px solid #f43f5e44; white-space:nowrap; }
  .arquivos { color:#d1d5db; font-size:13.5px; line-height:1.7; font-family:ui-monospace, monospace; }
  footer { margin-top:22px; color:#6b7280; font-size:12.5px; text-align:center; }
</style>
</head>
<body>
<div class="wrap">
  <header>
    <div class="marca">
      <div class="logo" aria-hidden="true">⑂</div>
      <div>
        <h1><span class="num">ARA 107</span> · Git do Zero</h1>
        <p class="sub">Versionamento essencial para quem está começando — commit, branch e merge clicando, sem medo.</p>
      </div>
    </div>
    <span class="selo">simulação local · 127.0.0.1:1070 · nenhum repositório real é tocado</span>
  </header>

  <section class="vidro heroi" aria-label="Grafo de commits">
    <h2>O grafo da sua história</h2>
    <p>Cada círculo é um commit (uma foto dos arquivos). As linhas mostram de quem cada foto nasceu; o círculo cheio é um merge.</p>
    <svg class="grafo" id="grafo" viewBox="0 0 1000 300" role="img" aria-label="Grafo de commits e branches"></svg>
  </section>

  <section class="vidro controles">
    <button class="acao" id="btn-commit">✎ Novo commit</button>
    <button class="acao" id="btn-branch">⑂ Criar branch e entrar</button>
    <button class="acao" id="btn-merge">⇤ Voltar à main e fazer merge</button>
    <button class="acao fantasma" id="btn-reset">↺ Recomeçar do zero</button>
    <p class="dica" id="dica"></p>
    <p class="erro" id="erro"></p>
  </section>

  <section class="numeros">
    <div class="vidro numero"><b id="n-commits">–</b><span>commits guardados</span></div>
    <div class="vidro numero"><b id="n-branches">–</b><span>branches (linhas do tempo)</span></div>
    <div class="vidro numero"><b id="n-arquivos">–</b><span>arquivos na mesa agora</span></div>
    <div class="vidro numero"><b id="n-head">–</b><span>branch atual (HEAD)</span></div>
  </section>

  <div class="grade">
    <section class="vidro cartao">
      <h2>O que aconteceu, passo a passo</h2>
      <div id="eventos"></div>
    </section>
    <div>
      <section class="vidro cartao" style="margin-bottom:16px">
        <h2>Histórico (git log)</h2>
        <div id="log"></div>
      </section>
      <section class="vidro cartao">
        <h2>Arquivos na mesa</h2>
        <div class="arquivos" id="arquivos"></div>
      </section>
    </div>
  </div>

  <footer>ARA 107 · commit é uma foto, branch é um ponteiro, merge junta duas linhas do tempo. Tudo simulado em memória.</footer>
</div>
<script>
const DEMO = __DADOS__;
let acoes = DEMO.acoes.slice();
let resultado = DEMO;
let contador = 0;
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"]/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));

function desenharGrafo(g) {
  const svg = $("grafo");
  const commits = g.commits;
  if (!commits.length) {
    svg.setAttribute("viewBox", "0 0 1000 160");
    svg.innerHTML = '<text x="500" y="84" fill="#9ca3af" font-size="16" text-anchor="middle">repositório vazio — faça o primeiro commit ✎</text>';
    return;
  }
  const branches = [];
  commits.forEach(c => { if (!branches.includes(c.branch)) branches.push(c.branch); });
  branches.sort((a, b) => (a === "main" ? -1 : b === "main" ? 1 : a.localeCompare(b)));
  const laneY = b => 74 + branches.indexOf(b) * 92;
  const passoX = Math.min(150, 860 / Math.max(1, commits.length - 1 || 1));
  const pos = {};
  commits.forEach((c, i) => { pos[c.id] = [80 + i * passoX, laneY(c.branch)]; });
  const altura = 74 + branches.length * 92 + 26;
  svg.setAttribute("viewBox", "0 0 1000 " + altura);
  let html = "";
  branches.forEach(b => {
    const y = laneY(b);
    html += '<line x1="40" y1="' + y + '" x2="965" y2="' + y + '" stroke="#ffffff14" stroke-width="2"/>';
    html += '<text class="rotulo-branch" x="40" y="' + (y - 34) + '" fill="' +
      (b === g.head ? "#fb7185" : "#9ca3af") + '">' + esc(b) + (b === g.head ? " ← você está aqui" : "") + "</text>";
  });
  commits.forEach(c => {
    c.pais.forEach((p, i) => {
      if (!pos[p]) return;
      const [x1, y1] = pos[p], [x2, y2] = pos[c.id];
      const mx = (x1 + x2) / 2;
      html += '<path class="fio' + (i > 0 ? " merge" : "") + '" d="M' + x1 + " " + y1 +
        " C " + mx + " " + y1 + ", " + mx + " " + y2 + ", " + x2 + " " + y2 + '"/>';
    });
  });
  commits.forEach(c => {
    const [x, y] = pos[c.id];
    const merge = c.pais.length > 1;
    html += '<g class="no' + (merge ? " merge" : "") + '"><circle cx="' + x + '" cy="' + y + '" r="15"/>' +
      '<text class="id" x="' + x + '" y="' + (y + 36) + '">' + esc(c.id) + "</text>" +
      '<text x="' + x + '" y="' + (y + 54) + '">' + esc(c.mensagem.split(":")[0].slice(0, 22)) + "</text></g>";
  });
  svg.innerHTML = html;
}

function desenhar(r) {
  resultado = r;
  desenharGrafo(r.grafo);
  $("n-commits").textContent = r.total_commits;
  $("n-branches").textContent = r.total_branches;
  $("n-arquivos").textContent = r.grafo.arquivos_na_mesa.length;
  $("n-head").textContent = r.grafo.head;
  $("eventos").innerHTML = r.eventos.map(e =>
    '<div class="evento"><code>$ ' + esc(e.acao) + "</code><p>↳ " + esc(e.descricao) + "</p></div>"
  ).join("") || '<p class="evento">Nenhuma ação ainda.</p>';
  $("log").innerHTML = r.log.map(c =>
    '<div class="log-item"><span class="id">' + esc(c.id) + "</span><span>" + esc(c.mensagem) +
    '</span><span class="pilula">' + esc(c.branch) + "</span></div>"
  ).join("") || '<p class="log-item">Sem commits ainda.</p>';
  $("arquivos").innerHTML = r.grafo.arquivos_na_mesa.map(a => "📄 " + esc(a)).join("<br>") ||
    "(mesa vazia)";
  const naMain = r.grafo.head === "main";
  const outras = r.grafo.branches.map(b => b.nome).filter(n => n !== "main");
  $("btn-branch").disabled = !naMain || r.total_commits === 0;
  $("btn-merge").disabled = naMain || outras.length === 0;
  $("dica").textContent = r.total_commits === 0
    ? "Comece com um commit: ele guarda a primeira foto dos arquivos."
    : naMain
      ? "Você está na main. Crie uma branch para experimentar sem bagunçar a linha principal."
      : "Você está numa branch de experimento. Commite à vontade e depois volte à main para o merge.";
}

async function enviar(novas) {
  $("erro").style.display = "none";
  const r = await fetch("/api/simular", { method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ acoes: novas }) });
  const d = await r.json();
  if (!r.ok) {
    $("erro").textContent = "⚠️ " + (d.erro || "algo deu errado");
    $("erro").style.display = "block";
    return false;
  }
  acoes = novas;
  desenhar(d);
  return true;
}

$("btn-commit").onclick = () => {
  contador++;
  const branch = resultado.grafo.head;
  const arquivo = branch === "main" ? "diario.txt" : "experimento.txt";
  enviar(acoes.concat([
    { tipo: "escrever", arquivo, conteudo: "entrada " + contador + " na branch " + branch + "\n" },
    { tipo: "add", arquivo: "." },
    { tipo: "commit", mensagem: "entrada " + contador + " (" + branch + ")" },
  ]));
};

$("btn-branch").onclick = () => {
  const existentes = resultado.grafo.branches.map(b => b.nome);
  let nome = "experimento", n = 2;
  while (existentes.includes(nome)) nome = "experimento-" + (n++);
  enviar(acoes.concat([{ tipo: "checkout", nome, criar: true }]));
};

$("btn-merge").onclick = () => {
  const atual = resultado.grafo.head;
  enviar(acoes.concat([
    { tipo: "checkout", nome: "main" },
    { tipo: "merge", nome: atual },
  ]));
};

$("btn-reset").onclick = () => { contador = 0; enviar([]); };

desenhar(DEMO);
</script>
</body>
</html>
"##;
