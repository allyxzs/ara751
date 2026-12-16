//! JSON manual (só stdlib): parser completo o bastante para a suíte
//! (objetos, listas, textos com escapes, números, booleanos, null) e
//! serialização do boletim.

use crate::nucleo::Boletim;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn como_objeto(&self) -> Option<&Vec<(String, Valor)>> {
        match self {
            Valor::Objeto(o) => Some(o),
            _ => None,
        }
    }
    pub fn como_lista(&self) -> Option<&Vec<Valor>> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn como_texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(t) => Some(t),
            _ => None,
        }
    }
    pub fn como_numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn como_bool(&self) -> Option<bool> {
        match self {
            Valor::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

pub fn analisar(texto: &str) -> Result<Valor, String> {
    let mut p = Parser {
        bytes: texto.as_bytes(),
        pos: 0,
    };
    p.espacos();
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.bytes.len() {
        return Err(format!("JSON inválido: sobra conteúdo na posição {}", p.pos));
    }
    Ok(v)
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn espiar(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn esperar(&mut self, b: u8) -> Result<(), String> {
        self.espacos();
        if self.espiar() == Some(b) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!(
                "JSON inválido: esperava '{}' na posição {}",
                b as char, self.pos
            ))
        }
    }

    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.espiar() {
            Some(b'{') => self.objeto(),
            Some(b'[') => self.lista(),
            Some(b'"') => Ok(Valor::Texto(self.texto()?)),
            Some(b't') => self.literal("true", Valor::Bool(true)),
            Some(b'f') => self.literal("false", Valor::Bool(false)),
            Some(b'n') => self.literal("null", Valor::Nulo),
            Some(_) => self.numero(),
            None => Err("JSON inválido: fim inesperado".into()),
        }
    }

    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(valor)
        } else {
            Err(format!("JSON inválido na posição {}", self.pos))
        }
    }

    fn objeto(&mut self) -> Result<Valor, String> {
        self.esperar(b'{')?;
        let mut pares = Vec::new();
        self.espacos();
        if self.espiar() == Some(b'}') {
            self.pos += 1;
            return Ok(Valor::Objeto(pares));
        }
        loop {
            self.espacos();
            let chave = self.texto()?;
            self.esperar(b':')?;
            let valor = self.valor()?;
            pares.push((chave, valor));
            self.espacos();
            match self.espiar() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                _ => return Err(format!("JSON inválido: esperava ',' ou '}}' na posição {}", self.pos)),
            }
        }
    }

    fn lista(&mut self) -> Result<Valor, String> {
        self.esperar(b'[')?;
        let mut itens = Vec::new();
        self.espacos();
        if self.espiar() == Some(b']') {
            self.pos += 1;
            return Ok(Valor::Lista(itens));
        }
        loop {
            itens.push(self.valor()?);
            self.espacos();
            match self.espiar() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                _ => return Err(format!("JSON inválido: esperava ',' ou ']' na posição {}", self.pos)),
            }
        }
    }

    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut out = String::new();
        loop {
            let b = self
                .espiar()
                .ok_or_else(|| "JSON inválido: texto sem fechar".to_string())?;
            match b {
                b'"' => {
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    self.pos += 1;
                    let esc = self
                        .espiar()
                        .ok_or_else(|| "JSON inválido: escape incompleto".to_string())?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'u' => out.push(self.unicode()?),
                        _ => return Err(format!("JSON inválido: escape desconhecido na posição {}", self.pos)),
                    }
                }
                _ => {
                    // copia um caractere UTF-8 inteiro
                    let resto = &self.bytes[self.pos..];
                    let s = std::str::from_utf8(resto)
                        .map_err(|_| "JSON inválido: UTF-8 quebrado".to_string())?;
                    let c = s.chars().next().unwrap();
                    out.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
    }

    fn unicode(&mut self) -> Result<char, String> {
        let ler4 = |p: &mut Parser<'a>| -> Result<u32, String> {
            let hex = p
                .bytes
                .get(p.pos..p.pos + 4)
                .ok_or_else(|| "JSON inválido: \\u incompleto".to_string())?;
            let hex = std::str::from_utf8(hex).map_err(|_| "JSON inválido: \\u".to_string())?;
            let code = u32::from_str_radix(hex, 16)
                .map_err(|_| "JSON inválido: \\u não é hexadecimal".to_string())?;
            p.pos += 4;
            Ok(code)
        };
        let mut code = ler4(self)?;
        if (0xD800..0xDC00).contains(&code)
            && self.bytes.get(self.pos..self.pos + 2) == Some(b"\\u")
        {
            self.pos += 2;
            let baixo = ler4(self)?;
            if (0xDC00..0xE000).contains(&baixo) {
                code = 0x10000 + ((code - 0xD800) << 10) + (baixo - 0xDC00);
            }
        }
        Ok(char::from_u32(code).unwrap_or('\u{fffd}'))
    }

    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while let Some(b) = self.espiar() {
            if b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos]).unwrap_or("");
        trecho
            .parse::<f64>()
            .map(Valor::Numero)
            .map_err(|_| format!("JSON inválido: número ruim na posição {inicio}"))
    }
}

pub fn texto_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn num(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{:.2}", v)
    }
}

pub fn boletim_json(b: &Boletim) -> String {
    let disciplinas: Vec<String> = b
        .disciplinas
        .iter()
        .map(|d| {
            format!(
                "{{\"nome\":{},\"nota\":{},\"conceito\":{},\"observacao\":{}}}",
                texto_json(d.nome),
                num(d.nota),
                texto_json(d.conceito),
                texto_json(&d.observacao)
            )
        })
        .collect();
    let testes: Vec<String> = b
        .testes
        .iter()
        .map(|t| {
            let rotulos: Vec<String> = t.rotulos.iter().map(|r| texto_json(r)).collect();
            format!(
                "{{\"nome\":{},\"arquivo\":{},\"duracao_ms\":{},\"asserts\":{},\"ramos_cobertos\":{},\"ramos_total\":{},\"cobertura_ramos\":{},\"flaky\":{},\"nota\":{},\"conceito\":{},\"rotulos\":[{}]}}",
                texto_json(&t.teste.nome),
                texto_json(&t.teste.arquivo),
                num(t.teste.duracao_ms),
                t.teste.asserts,
                t.teste.ramos_cobertos,
                t.teste.ramos_total,
                t.cobertura_ramos.map(num).unwrap_or_else(|| "null".into()),
                t.teste.flaky,
                num(t.nota),
                texto_json(t.conceito),
                rotulos.join(",")
            )
        })
        .collect();
    let grupos: Vec<String> = b
        .grupos_redundantes
        .iter()
        .map(|g| {
            let nomes: Vec<String> = g.testes.iter().map(|n| texto_json(n)).collect();
            format!(
                "{{\"assinatura\":{},\"testes\":[{}],\"economia_ms\":{}}}",
                texto_json(&g.assinatura),
                nomes.join(","),
                num(g.economia_ms)
            )
        })
        .collect();
    let recomendacoes: Vec<String> = b.recomendacoes.iter().map(|r| texto_json(r)).collect();
    format!(
        "{{\"suite\":{},\"data_referencia\":{},\"total_testes\":{},\"duracao_total_ms\":{},\"duracao_media_ms\":{},\"duracao_p95_ms\":{},\"asserts_total\":{},\"asserts_media\":{},\"sem_assert\":{},\"fracos\":{},\"lentos\":{},\"muito_lentos\":{},\"redundantes\":{},\"instaveis\":{},\"cobertura_ramos\":{},\"disciplinas\":[{}],\"nota_final\":{},\"conceito\":{},\"carimbo\":{},\"economia_potencial_ms\":{},\"grupos_redundantes\":[{}],\"testes\":[{}],\"recomendacoes\":[{}]}}",
        texto_json(&b.suite),
        texto_json(&b.data_referencia),
        b.total_testes,
        num(b.duracao_total_ms),
        num(b.duracao_media_ms),
        num(b.duracao_p95_ms),
        b.asserts_total,
        num(b.asserts_media),
        b.sem_assert,
        b.fracos,
        b.lentos,
        b.muito_lentos,
        b.redundantes,
        b.instaveis,
        b.cobertura_ramos.map(num).unwrap_or_else(|| "null".into()),
        disciplinas.join(","),
        num(b.nota_final),
        texto_json(b.conceito),
        texto_json(b.carimbo),
        num(b.economia_potencial_ms),
        grupos.join(","),
        testes.join(","),
        recomendacoes.join(",")
    )
}

/// Lê um campo string de um objeto JSON simples (corpo do POST).
pub fn campo_string(corpo: &str, campo: &str) -> Option<String> {
    let valor = analisar(corpo).ok()?;
    valor
        .como_objeto()?
        .iter()
        .find(|(k, _)| k == campo)
        .and_then(|(_, v)| v.como_texto().map(|s| s.to_string()))
}
