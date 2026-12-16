//! JSON mínimo (só stdlib): parser e serializador suficientes para
//! as ações do simulador e para a API. Determinístico: objetos
//! mantêm a ordem de inserção.

use std::fmt::Write as _;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Json>),
    Objeto(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, chave: &str) -> Option<&Json> {
        match self {
            Json::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn texto(&self) -> Option<&str> {
        match self {
            Json::Texto(s) => Some(s),
            _ => None,
        }
    }

    pub fn lista(&self) -> Option<&[Json]> {
        match self {
            Json::Lista(l) => Some(l),
            _ => None,
        }
    }

    pub fn bool(&self) -> Option<bool> {
        match self {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn para_texto(&self) -> String {
        let mut s = String::new();
        self.escrever(&mut s, false, 0);
        s
    }

    pub fn para_texto_bonito(&self) -> String {
        let mut s = String::new();
        self.escrever(&mut s, true, 0);
        s.push('\n');
        s
    }

    fn escrever(&self, s: &mut String, bonito: bool, nivel: usize) {
        match self {
            Json::Nulo => s.push_str("null"),
            Json::Bool(b) => s.push_str(if *b { "true" } else { "false" }),
            Json::Numero(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    let _ = write!(s, "{}", *n as i64);
                } else {
                    let _ = write!(s, "{n}");
                }
            }
            Json::Texto(t) => s.push_str(&escapar(t)),
            Json::Lista(itens) => {
                if itens.is_empty() {
                    s.push_str("[]");
                    return;
                }
                s.push('[');
                for (i, item) in itens.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    if bonito {
                        s.push('\n');
                        s.push_str(&"  ".repeat(nivel + 1));
                    }
                    item.escrever(s, bonito, nivel + 1);
                }
                if bonito {
                    s.push('\n');
                    s.push_str(&"  ".repeat(nivel));
                }
                s.push(']');
            }
            Json::Objeto(pares) => {
                if pares.is_empty() {
                    s.push_str("{}");
                    return;
                }
                s.push('{');
                for (i, (k, v)) in pares.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    if bonito {
                        s.push('\n');
                        s.push_str(&"  ".repeat(nivel + 1));
                    }
                    s.push_str(&escapar(k));
                    s.push(':');
                    if bonito {
                        s.push(' ');
                    }
                    v.escrever(s, bonito, nivel + 1);
                }
                if bonito {
                    s.push('\n');
                    s.push_str(&"  ".repeat(nivel));
                }
                s.push('}');
            }
        }
    }
}

/// Texto JSON escapado, com aspas.
pub fn escapar(t: &str) -> String {
    let mut s = String::with_capacity(t.len() + 2);
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", c as u32);
            }
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

pub fn obj(pares: Vec<(&str, Json)>) -> Json {
    Json::Objeto(pares.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

pub fn txt(s: &str) -> Json {
    Json::Texto(s.to_string())
}

pub fn num(n: usize) -> Json {
    Json::Numero(n as f64)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn pular_espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn esperar(&mut self, b: u8) -> Result<(), String> {
        self.pular_espacos();
        if self.pos < self.bytes.len() && self.bytes[self.pos] == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("JSON inválido na posição {}", self.pos))
        }
    }

    fn valor(&mut self) -> Result<Json, String> {
        self.pular_espacos();
        match self.bytes.get(self.pos) {
            Some(b'{') => {
                self.pos += 1;
                let mut pares = Vec::new();
                self.pular_espacos();
                if self.bytes.get(self.pos) == Some(&b'}') {
                    self.pos += 1;
                    return Ok(Json::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Json::Texto(s) => s,
                        _ => return Err("chave de objeto precisa ser texto".into()),
                    };
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.pular_espacos();
                    match self.bytes.get(self.pos) {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => {
                            self.pos += 1;
                            return Ok(Json::Objeto(pares));
                        }
                        _ => return Err(format!("JSON inválido na posição {}", self.pos)),
                    }
                }
            }
            Some(b'[') => {
                self.pos += 1;
                let mut itens = Vec::new();
                self.pular_espacos();
                if self.bytes.get(self.pos) == Some(&b']') {
                    self.pos += 1;
                    return Ok(Json::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.pular_espacos();
                    match self.bytes.get(self.pos) {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(Json::Lista(itens));
                        }
                        _ => return Err(format!("JSON inválido na posição {}", self.pos)),
                    }
                }
            }
            Some(b'"') => Ok(Json::Texto(self.texto()?)),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'n') => self.literal("null", Json::Nulo),
            Some(_) => self.numero(),
            None => Err("JSON vazio".into()),
        }
    }

    fn literal(&mut self, palavra: &str, valor: Json) -> Result<Json, String> {
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(valor)
        } else {
            Err(format!("JSON inválido na posição {}", self.pos))
        }
    }

    fn numero(&mut self) -> Result<Json, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos])
            .map_err(|_| "número inválido".to_string())?;
        trecho
            .parse::<f64>()
            .map(Json::Numero)
            .map_err(|_| format!("número inválido: {trecho}"))
    }

    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut s = String::new();
        loop {
            let b = *self
                .bytes
                .get(self.pos)
                .ok_or("texto sem fechar no JSON")?;
            match b {
                b'"' => {
                    self.pos += 1;
                    return Ok(s);
                }
                b'\\' => {
                    self.pos += 1;
                    let esc = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match esc {
                        b'"' => s.push('"'),
                        b'\\' => s.push('\\'),
                        b'/' => s.push('/'),
                        b'n' => s.push('\n'),
                        b'r' => s.push('\r'),
                        b't' => s.push('\t'),
                        b'b' => s.push('\u{0008}'),
                        b'f' => s.push('\u{000C}'),
                        b'u' => {
                            let hex = self
                                .bytes
                                .get(self.pos..self.pos + 4)
                                .ok_or("\\u incompleto")?;
                            let hex = std::str::from_utf8(hex).map_err(|_| "\\u inválido")?;
                            let codigo =
                                u32::from_str_radix(hex, 16).map_err(|_| "\\u inválido")?;
                            self.pos += 4;
                            // Pares substitutos (emoji) — junta os dois.
                            if (0xD800..0xDC00).contains(&codigo)
                                && self.bytes.get(self.pos) == Some(&b'\\')
                                && self.bytes.get(self.pos + 1) == Some(&b'u')
                            {
                                let hex2 = std::str::from_utf8(
                                    self.bytes
                                        .get(self.pos + 2..self.pos + 6)
                                        .ok_or("\\u incompleto")?,
                                )
                                .map_err(|_| "\\u inválido")?;
                                let baixo = u32::from_str_radix(hex2, 16)
                                    .map_err(|_| "\\u inválido")?;
                                self.pos += 6;
                                let c = 0x10000 + ((codigo - 0xD800) << 10) + (baixo - 0xDC00);
                                s.push(char::from_u32(c).ok_or("\\u inválido")?);
                            } else {
                                s.push(char::from_u32(codigo).ok_or("\\u inválido")?);
                            }
                        }
                        _ => return Err("escape desconhecido no JSON".into()),
                    }
                }
                _ => {
                    // Copia o caractere UTF-8 inteiro.
                    let resto = std::str::from_utf8(&self.bytes[self.pos..])
                        .map_err(|_| "UTF-8 inválido no JSON")?;
                    let c = resto.chars().next().ok_or("texto sem fechar")?;
                    s.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
    }
}

pub fn analisar(texto: &str) -> Result<Json, String> {
    let mut p = Parser {
        bytes: texto.as_bytes(),
        pos: 0,
    };
    let v = p.valor()?;
    p.pular_espacos();
    if p.pos != p.bytes.len() {
        return Err(format!("sobrou conteúdo depois do JSON (posição {})", p.pos));
    }
    Ok(v)
}
