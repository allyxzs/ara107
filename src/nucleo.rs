//! Núcleo do ARA 107 Git do Zero: um repositório Git simulado em
//! memória, fiel às ideias que importam para quem está começando —
//! foto dos arquivos a cada commit, área de preparo (add), branches
//! como ponteiros, checkout que troca a foto e merge de três vias
//! com detecção de conflito. Nada toca o disco nem o Git de verdade:
//! é o quintal seguro para errar sem medo.

use crate::json::{num, obj, txt, Json};
use std::collections::{BTreeMap, BTreeSet};

pub const VERSAO: &str = "1.0.0";
pub const DATA_REFERENCIA: &str = "2026-12-16";
pub const PORTA_PADRAO: u16 = 1070;

#[derive(Debug, Clone)]
pub struct Commit {
    pub id: String,
    pub mensagem: String,
    pub pais: Vec<String>,
    pub arquivos: BTreeMap<String, String>, // a foto completa
    pub branch: String,                     // onde nasceu
    pub ordem: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Repo {
    pub commits: Vec<Commit>,
    pub branches: BTreeMap<String, String>, // nome -> id do commit
    pub head: String,                       // branch atual
    pub trabalho: BTreeMap<String, String>, // arquivos como estão agora
    pub preparo: BTreeMap<String, Option<String>>, // add: None = apagado
}

fn hash_id(semente: &str) -> String {
    // FNV-1a de 64 bits, 7 dígitos hexadecimais — cara de hash curto do Git.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in semente.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:07x}", h & 0x0fff_ffff)
}

impl Repo {
    pub fn novo() -> Self {
        Repo {
            head: "main".to_string(),
            ..Default::default()
        }
    }

    fn buscar_commit(&self, id: &str) -> Option<&Commit> {
        self.commits.iter().find(|c| c.id == id)
    }

    pub fn head_id(&self) -> Option<&str> {
        self.branches.get(&self.head).map(|s| s.as_str())
    }

    fn foto_head(&self) -> BTreeMap<String, String> {
        self.head_id()
            .and_then(|id| self.buscar_commit(id))
            .map(|c| c.arquivos.clone())
            .unwrap_or_default()
    }

    fn sujo(&self) -> bool {
        self.trabalho != self.foto_head() || !self.preparo.is_empty()
    }

    pub fn escrever(&mut self, arquivo: &str, conteudo: &str) -> Result<String, String> {
        validar_arquivo(arquivo)?;
        let existia = self.trabalho.contains_key(arquivo);
        self.trabalho
            .insert(arquivo.to_string(), conteudo.to_string());
        Ok(if existia {
            format!("você editou {arquivo} na mesa de trabalho — o Git percebeu, mas ainda não guardou nada")
        } else {
            format!("arquivo novo na mesa: {arquivo}. O Git vê, mas só guarda depois do add + commit")
        })
    }

    pub fn apagar(&mut self, arquivo: &str) -> Result<String, String> {
        if self.trabalho.remove(arquivo).is_none() {
            return Err(format!("não há {arquivo} na mesa para apagar"));
        }
        Ok(format!(
            "você apagou {arquivo} da mesa; a foto do último commit continua guardando ele"
        ))
    }

    pub fn add(&mut self, arquivo: &str) -> Result<String, String> {
        if arquivo == "." {
            let foto = self.foto_head();
            let mut quantos = 0;
            for (nome, conteudo) in &self.trabalho {
                if foto.get(nome) != Some(conteudo) {
                    self.preparo.insert(nome.clone(), Some(conteudo.clone()));
                    quantos += 1;
                }
            }
            for nome in foto.keys() {
                if !self.trabalho.contains_key(nome) {
                    self.preparo.insert(nome.clone(), None);
                    quantos += 1;
                }
            }
            if quantos == 0 {
                return Ok("add . não achou nada novo: a mesa está igual à última foto".into());
            }
            return Ok(format!(
                "add . preparou {quantos} mudança(s): é a caixa que vai entrar na próxima foto"
            ));
        }
        validar_arquivo(arquivo)?;
        if let Some(conteudo) = self.trabalho.get(arquivo) {
            self.preparo
                .insert(arquivo.to_string(), Some(conteudo.clone()));
            Ok(format!(
                "{arquivo} entrou na área de preparo — o add é você dizendo \"isto aqui vai na foto\""
            ))
        } else if self.foto_head().contains_key(arquivo) {
            self.preparo.insert(arquivo.to_string(), None);
            Ok(format!(
                "o apagamento de {arquivo} foi preparado para a próxima foto"
            ))
        } else {
            Err(format!(
                "não achei {arquivo} na mesa — confira o nome (aqui não há arquivo com esse nome)"
            ))
        }
    }

    pub fn commit(&mut self, mensagem: &str) -> Result<String, String> {
        if mensagem.trim().is_empty() {
            return Err("commit precisa de uma mensagem: é o recado para o seu eu do futuro".into());
        }
        if self.preparo.is_empty() {
            return Err(
                "nada preparado para fotografar — use add antes do commit (git add arquivo)"
                    .into(),
            );
        }
        let mut foto = self.foto_head();
        for (nome, conteudo) in std::mem::take(&mut self.preparo) {
            match conteudo {
                Some(c) => {
                    foto.insert(nome, c);
                }
                None => {
                    foto.remove(&nome);
                }
            }
        }
        let pais: Vec<String> = self.head_id().map(|id| vec![id.to_string()]).unwrap_or_default();
        let ordem = self.commits.len() + 1;
        let semente = format!(
            "{mensagem}|{}|{ordem}|{:?}",
            pais.join(","),
            foto.iter().collect::<Vec<_>>()
        );
        let id = hash_id(&semente);
        let arquivos_na_foto = foto.len();
        self.commits.push(Commit {
            id: id.clone(),
            mensagem: mensagem.to_string(),
            pais,
            arquivos: foto,
            branch: self.head.clone(),
            ordem,
        });
        self.branches.insert(self.head.clone(), id.clone());
        Ok(format!(
            "commit {id} guardado na branch {}: \"{mensagem}\" — foto com {arquivos_na_foto} arquivo(s), para sempre",
            self.head
        ))
    }

    pub fn branch(&mut self, nome: &str) -> Result<String, String> {
        validar_branch(nome)?;
        let atual = self
            .head_id()
            .ok_or("faça o primeiro commit antes de criar uma branch")?
            .to_string();
        if self.branches.contains_key(nome) {
            return Err(format!("a branch {nome} já existe"));
        }
        self.branches.insert(nome.to_string(), atual);
        Ok(format!(
            "branch {nome} criada apontando para a foto atual — uma linha do tempo paralela, sem copiar nada"
        ))
    }

    pub fn checkout(&mut self, nome: &str, criar: bool) -> Result<String, String> {
        if criar {
            self.branch(nome)?;
        }
        if nome == self.head && !criar {
            return Ok(format!("você já está na branch {nome}"));
        }
        let destino = self
            .branches
            .get(nome)
            .ok_or_else(|| format!("não existe a branch {nome} — crie com branch {nome}"))?
            .clone();
        if self.sujo() {
            return Err(
                "há mudanças não guardadas na mesa: faça add + commit antes de trocar de branch, \
                 senão elas se misturam com a outra foto"
                    .into(),
            );
        }
        self.head = nome.to_string();
        self.trabalho = self
            .buscar_commit(&destino)
            .map(|c| c.arquivos.clone())
            .unwrap_or_default();
        self.preparo.clear();
        Ok(format!(
            "você trocou para a branch {nome}: a mesa foi remontada com a foto do commit {destino}"
        ))
    }

    fn ancestrais(&self, id: &str) -> BTreeSet<String> {
        let mut vistos = BTreeSet::new();
        let mut pilha = vec![id.to_string()];
        while let Some(atual) = pilha.pop() {
            if vistos.insert(atual.clone()) {
                if let Some(c) = self.buscar_commit(&atual) {
                    pilha.extend(c.pais.iter().cloned());
                }
            }
        }
        vistos
    }

    pub fn merge(&mut self, nome: &str) -> Result<String, String> {
        if nome == self.head {
            return Err("merge da branch nela mesma não faz sentido".into());
        }
        let outro_id = self
            .branches
            .get(nome)
            .ok_or_else(|| format!("não existe a branch {nome}"))?
            .clone();
        let meu_id = self
            .head_id()
            .ok_or("faça o primeiro commit antes do merge")?
            .to_string();
        if self.sujo() {
            return Err("guarde as mudanças da mesa (add + commit) antes do merge".into());
        }
        let meus_ancestrais = self.ancestrais(&meu_id);
        if meus_ancestrais.contains(&outro_id) {
            return Ok(format!(
                "a branch {nome} já está dentro da {} — nada para juntar",
                self.head
            ));
        }
        let outros_ancestrais = self.ancestrais(&outro_id);
        if outros_ancestrais.contains(&meu_id) {
            // Fast-forward: só avançar o ponteiro.
            self.branches.insert(self.head.clone(), outro_id.clone());
            self.trabalho = self
                .buscar_commit(&outro_id)
                .map(|c| c.arquivos.clone())
                .unwrap_or_default();
            return Ok(format!(
                "merge rápido (fast-forward): a {} só avançou até o commit {outro_id} da {nome}, sem commit novo",
                self.head
            ));
        }
        // Merge de três vias a partir do ancestral comum mais recente.
        let base_id = meus_ancestrais
            .intersection(&outros_ancestrais)
            .filter_map(|id| self.buscar_commit(id))
            .max_by_key(|c| c.ordem)
            .map(|c| c.id.clone())
            .ok_or("as branches não têm ancestral comum")?;
        let base = self.buscar_commit(&base_id).unwrap().arquivos.clone();
        let meu = self.buscar_commit(&meu_id).unwrap().arquivos.clone();
        let outro = self.buscar_commit(&outro_id).unwrap().arquivos.clone();
        let nomes: BTreeSet<&String> = base.keys().chain(meu.keys()).chain(outro.keys()).collect();
        let mut foto = BTreeMap::new();
        let mut conflitos = Vec::new();
        for nome_arq in nomes {
            let b = base.get(nome_arq);
            let m = meu.get(nome_arq);
            let o = outro.get(nome_arq);
            let escolhido = if m == o {
                m
            } else if m == b {
                o // só o outro lado mudou
            } else if o == b {
                m // só o meu lado mudou
            } else {
                conflitos.push(nome_arq.clone());
                continue;
            };
            if let Some(conteudo) = escolhido {
                foto.insert(nome_arq.clone(), conteudo.clone());
            }
        }
        if !conflitos.is_empty() {
            return Err(format!(
                "conflito de merge em {}: os dois lados mudaram o mesmo arquivo de jeitos diferentes. \
                 No Git de verdade você escolheria o texto final e faria um commit — aqui, nada foi juntado",
                conflitos.join(", ")
            ));
        }
        let ordem = self.commits.len() + 1;
        let mensagem = format!("merge da branch {nome} em {}", self.head);
        let semente = format!("{mensagem}|{meu_id},{outro_id}|{ordem}");
        let id = hash_id(&semente);
        self.commits.push(Commit {
            id: id.clone(),
            mensagem,
            pais: vec![meu_id, outro_id],
            arquivos: foto.clone(),
            branch: self.head.clone(),
            ordem,
        });
        self.branches.insert(self.head.clone(), id.clone());
        self.trabalho = foto;
        Ok(format!(
            "merge feito: commit {id} junta as duas linhas do tempo (dois pais) na branch {}",
            self.head
        ))
    }

    pub fn status_json(&self) -> Json {
        let foto = self.foto_head();
        let mut novos = Vec::new();
        let mut modificados = Vec::new();
        let mut apagados = Vec::new();
        for (nome, conteudo) in &self.trabalho {
            match foto.get(nome) {
                None => novos.push(txt(nome)),
                Some(c) if c != conteudo => modificados.push(txt(nome)),
                _ => {}
            }
        }
        for nome in foto.keys() {
            if !self.trabalho.contains_key(nome) {
                apagados.push(txt(nome));
            }
        }
        obj(vec![
            ("branch", txt(&self.head)),
            ("novos", Json::Lista(novos)),
            ("modificados", Json::Lista(modificados)),
            ("apagados", Json::Lista(apagados)),
            (
                "preparados",
                Json::Lista(self.preparo.keys().map(|k| txt(k)).collect()),
            ),
        ])
    }

    pub fn grafo_json(&self) -> Json {
        let commits = self
            .commits
            .iter()
            .map(|c| {
                obj(vec![
                    ("id", txt(&c.id)),
                    ("mensagem", txt(&c.mensagem)),
                    (
                        "pais",
                        Json::Lista(c.pais.iter().map(|p| txt(p)).collect()),
                    ),
                    ("branch", txt(&c.branch)),
                    ("ordem", num(c.ordem)),
                    ("arquivos", num(c.arquivos.len())),
                ])
            })
            .collect();
        let branches = self
            .branches
            .iter()
            .map(|(nome, id)| obj(vec![("nome", txt(nome)), ("commit", txt(id))]))
            .collect();
        obj(vec![
            ("commits", Json::Lista(commits)),
            ("branches", Json::Lista(branches)),
            ("head", txt(&self.head)),
            (
                "arquivos_na_mesa",
                Json::Lista(self.trabalho.keys().map(|k| txt(k)).collect()),
            ),
        ])
    }

    pub fn log(&self) -> Vec<&Commit> {
        let Some(id) = self.head_id() else {
            return Vec::new();
        };
        let alcancaveis = self.ancestrais(id);
        let mut lista: Vec<&Commit> = self
            .commits
            .iter()
            .filter(|c| alcancaveis.contains(&c.id))
            .collect();
        lista.sort_by_key(|c| std::cmp::Reverse(c.ordem));
        lista
    }
}

fn validar_arquivo(nome: &str) -> Result<(), String> {
    if nome.is_empty()
        || nome.contains('/')
        || nome.contains('\\')
        || nome.starts_with('.')
        || nome.chars().any(|c| c.is_whitespace())
    {
        return Err(format!(
            "nome de arquivo estranho: {nome:?} — use algo simples como receita.txt"
        ));
    }
    Ok(())
}

fn validar_branch(nome: &str) -> Result<(), String> {
    if nome.is_empty()
        || !nome
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return Err(format!(
            "nome de branch estranho: {nome:?} — use letras minúsculas, números e hífen, como minha-ideia"
        ));
    }
    Ok(())
}

/// Executa uma ação JSON e devolve o evento (descrição em português).
fn executar_acao(repo: &mut Repo, acao: &Json) -> Result<Json, String> {
    let tipo = acao
        .get("tipo")
        .and_then(|v| v.texto())
        .ok_or("cada ação precisa de \"tipo\"")?;
    let campo = |nome: &str| -> Result<&str, String> {
        acao.get(nome)
            .and_then(|v| v.texto())
            .ok_or_else(|| format!("ação {tipo} precisa do campo \"{nome}\""))
    };
    let (rotulo, descricao) = match tipo {
        "escrever" => {
            let arquivo = campo("arquivo")?;
            let conteudo = campo("conteudo")?;
            (format!("escrever {arquivo}"), repo.escrever(arquivo, conteudo)?)
        }
        "apagar" => {
            let arquivo = campo("arquivo")?;
            (format!("apagar {arquivo}"), repo.apagar(arquivo)?)
        }
        "add" => {
            let arquivo = campo("arquivo")?;
            (format!("git add {arquivo}"), repo.add(arquivo)?)
        }
        "commit" => {
            let mensagem = campo("mensagem")?;
            (
                format!("git commit -m \"{mensagem}\""),
                repo.commit(mensagem)?,
            )
        }
        "branch" => {
            let nome = campo("nome")?;
            (format!("git branch {nome}"), repo.branch(nome)?)
        }
        "checkout" => {
            let nome = campo("nome")?;
            let criar = acao.get("criar").and_then(|v| v.bool()).unwrap_or(false);
            (
                if criar {
                    format!("git checkout -b {nome}")
                } else {
                    format!("git checkout {nome}")
                },
                repo.checkout(nome, criar)?,
            )
        }
        "merge" => {
            let nome = campo("nome")?;
            (format!("git merge {nome}"), repo.merge(nome)?)
        }
        outro => return Err(format!("ação desconhecida: {outro}")),
    };
    Ok(obj(vec![
        ("acao", txt(&rotulo)),
        ("descricao", txt(&descricao)),
        ("branch", txt(&repo.head)),
    ]))
}

/// Roda a lista de ações num repositório novo e resume tudo em JSON.
pub fn executar_acoes(acoes: &Json) -> Result<Json, String> {
    let lista = acoes
        .lista()
        .ok_or("\"acoes\" precisa ser uma lista de ações")?;
    if lista.len() > 200 {
        return Err("no máximo 200 ações por simulação".into());
    }
    let mut repo = Repo::novo();
    let mut eventos = Vec::new();
    for acao in lista {
        eventos.push(executar_acao(&mut repo, acao)?);
    }
    let log = repo
        .log()
        .iter()
        .map(|c| {
            obj(vec![
                ("id", txt(&c.id)),
                ("mensagem", txt(&c.mensagem)),
                ("branch", txt(&c.branch)),
            ])
        })
        .collect();
    Ok(obj(vec![
        ("eventos", Json::Lista(eventos)),
        ("grafo", repo.grafo_json()),
        ("status", repo.status_json()),
        ("log", Json::Lista(log)),
        ("total_commits", num(repo.commits.len())),
        ("total_branches", num(repo.branches.len())),
    ]))
}

fn acao_escrever(arquivo: &str, conteudo: &str) -> Json {
    obj(vec![
        ("tipo", txt("escrever")),
        ("arquivo", txt(arquivo)),
        ("conteudo", txt(conteudo)),
    ])
}

fn acao_simples(tipo: &str, campo: &str, valor: &str) -> Json {
    obj(vec![("tipo", txt(tipo)), (campo, txt(valor))])
}

/// A história da demo: dois commits na main, uma branch de ideias,
/// um commit de cada lado e o merge que junta tudo.
pub fn acoes_demo() -> Json {
    Json::Lista(vec![
        acao_escrever("README.md", "# Meu projeto\nComeçando do zero.\n"),
        acao_simples("add", "arquivo", "README.md"),
        acao_simples("commit", "mensagem", "primeiro commit: o README"),
        acao_escrever("receita.txt", "Bolo de cenoura\n3 cenouras, 4 ovos...\n"),
        acao_simples("add", "arquivo", "."),
        acao_simples("commit", "mensagem", "receita do bolo"),
        acao_simples("branch", "nome", "ideias"),
        acao_simples("checkout", "nome", "ideias"),
        acao_escrever("ideias.txt", "Testar cobertura de chocolate.\n"),
        acao_simples("add", "arquivo", "."),
        acao_simples("commit", "mensagem", "ideia da cobertura"),
        acao_simples("checkout", "nome", "main"),
        acao_escrever("lista.txt", "cenoura\novos\nchocolate\n"),
        acao_simples("add", "arquivo", "."),
        acao_simples("commit", "mensagem", "lista de compras"),
        acao_simples("merge", "nome", "ideias"),
    ])
}

pub fn demo() -> Json {
    let resultado = executar_acoes(&acoes_demo()).expect("demo é válida");
    let Json::Objeto(mut pares) = resultado else {
        unreachable!()
    };
    pares.push(("referencia".into(), txt(DATA_REFERENCIA)));
    pares.push(("acoes".into(), acoes_demo()));
    Json::Objeto(pares)
}

pub fn relatorio(resultado: &Json, titulo: &str) -> String {
    let mut linhas = vec![titulo.to_string(), String::new()];
    if let Some(eventos) = resultado.get("eventos").and_then(|v| v.lista()) {
        for (i, e) in eventos.iter().enumerate() {
            let acao = e.get("acao").and_then(|v| v.texto()).unwrap_or("");
            let descricao = e.get("descricao").and_then(|v| v.texto()).unwrap_or("");
            linhas.push(format!("{:>2}. $ {acao}", i + 1));
            linhas.push(format!("    ↳ {descricao}"));
        }
    }
    linhas.push(String::new());
    linhas.push("Histórico (git log, do mais novo ao mais antigo):".into());
    if let Some(log) = resultado.get("log").and_then(|v| v.lista()) {
        for c in log {
            linhas.push(format!(
                "  {}  {}  [{}]",
                c.get("id").and_then(|v| v.texto()).unwrap_or(""),
                c.get("mensagem").and_then(|v| v.texto()).unwrap_or(""),
                c.get("branch").and_then(|v| v.texto()).unwrap_or(""),
            ));
        }
    }
    let commits = resultado
        .get("total_commits")
        .map(|v| v.para_texto())
        .unwrap_or_default();
    let branches = resultado
        .get("total_branches")
        .map(|v| v.para_texto())
        .unwrap_or_default();
    linhas.push(String::new());
    linhas.push(format!(
        "Total: {commits} commits, {branches} branches. Nada saiu desta máquina."
    ));
    linhas.join("\n") + "\n"
}

pub fn relatorio_demo() -> String {
    relatorio(
        &demo(),
        &format!(
            "ARA 107 · Git do Zero — demonstração (referência {DATA_REFERENCIA})\n\
             Repositório simulado em memória: nenhum Git de verdade é tocado."
        ),
    )
}
