//! JSON manual (só stdlib): parser completo o bastante para o arquivo de
//! deploy (objetos, listas, textos, números, booleanos, null) e serialização
//! do relatório.

use crate::nucleo::Relatorio;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn campo(&self, nome: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == nome).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Num(n) => Some(*n),
            _ => None,
        }
    }
    pub fn booleano(&self) -> Option<bool> {
        match self {
            Valor::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

pub fn analisar_json(texto: &str) -> Result<Valor, String> {
    let mut p = Parser { bytes: texto.as_bytes(), pos: 0 };
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.bytes.len() {
        return Err(format!("sobrou texto após o JSON na posição {}", p.pos));
    }
    Ok(v)
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.espacos();
        self.bytes.get(self.pos).copied().ok_or_else(|| "fim inesperado do JSON".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava '{}' na posição {}", b as char, self.pos))
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut pares = Vec::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err("chave de objeto precisa ser texto".into()),
                    };
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        c => return Err(format!("esperava ',' ou '}}', achei '{}'", c as char)),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        c => return Err(format!("esperava ',' ou ']', achei '{}'", c as char)),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut out = String::new();
        loop {
            let b = *self.bytes.get(self.pos).ok_or("texto sem fechar")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = |p: &mut Self| -> Result<u32, String> {
                                let s = std::str::from_utf8(
                                    p.bytes.get(p.pos..p.pos + 4).ok_or("\\u incompleto")?,
                                )
                                .map_err(|_| "\\u inválido")?;
                                p.pos += 4;
                                u32::from_str_radix(s, 16).map_err(|_| "\\u inválido".to_string())
                            };
                            let mut codigo = hex(self)?;
                            if (0xD800..0xDC00).contains(&codigo)
                                && self.bytes[self.pos..].starts_with(b"\\u")
                            {
                                self.pos += 2;
                                let baixo = hex(self)?;
                                codigo = 0x10000 + ((codigo - 0xD800) << 10) + (baixo - 0xDC00);
                            }
                            out.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape inválido em texto JSON".into()),
                    }
                }
                _ => {
                    // Reconstrói o caractere UTF-8 a partir do primeiro byte.
                    let inicio = self.pos - 1;
                    let extra = if b >= 0xF0 { 3 } else if b >= 0xE0 { 2 } else if b >= 0xC0 { 1 } else { 0 };
                    let fim = (inicio + 1 + extra).min(self.bytes.len());
                    match std::str::from_utf8(&self.bytes[inicio..fim]) {
                        Ok(s) => {
                            out.push_str(s);
                            self.pos = fim;
                        }
                        Err(_) => return Err("UTF-8 inválido em texto JSON".into()),
                    }
                }
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        self.espacos();
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.bytes[inicio..self.pos]).unwrap_or("");
        s.parse::<f64>()
            .map(Valor::Num)
            .map_err(|_| format!("número inválido na posição {inicio}"))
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
    format!("{:.2}", v)
}

pub fn relatorio_json(r: &Relatorio) -> String {
    let janelas: Vec<String> = r
        .janelas
        .iter()
        .map(|j| {
            let viol: Vec<String> = j.violacoes.iter().map(|v| texto_json(v)).collect();
            format!(
                "{{\"min\":{},\"requisicoes\":{},\"erros\":{},\"erro_pct\":{},\"p95_ms\":{},\"saturacao_pct\":{},\"suficiente\":{},\"violacoes\":[{}],\"consecutivas\":{}}}",
                num(j.min), j.requisicoes, j.erros, num(j.erro_pct), num(j.p95_ms),
                num(j.saturacao_pct), j.suficiente, viol.join(","), j.consecutivas
            )
        })
        .collect();
    let plano: Vec<String> = r
        .plano
        .iter()
        .map(|p| {
            format!(
                "{{\"ordem\":{},\"titulo\":{},\"detalhe\":{},\"minutos\":{}}}",
                p.ordem,
                texto_json(&p.titulo),
                texto_json(&p.detalhe),
                num(p.minutos)
            )
        })
        .collect();
    format!(
        "{{\"servico\":{},\"versao_nova\":{},\"versao_anterior\":{},\"decisao\":{},\"motivo\":{},\"minuto_disparo\":{},\"requisicoes_afetadas\":{},\"erros_excedentes\":{},\"duracao_plano_min\":{},\"projecao_erros_30min_sem_rollback\":{},\"projecao_erros_30min_com_rollback\":{},\"janelas\":[{}],\"plano\":[{}]}}",
        texto_json(&r.servico),
        texto_json(&r.versao_nova),
        texto_json(&r.versao_anterior),
        texto_json(r.decisao),
        texto_json(&r.motivo),
        r.minuto_disparo.map(num).unwrap_or_else(|| "null".into()),
        r.requisicoes_afetadas,
        num(r.erros_excedentes),
        num(r.duracao_plano_min),
        num(r.projecao_sem_rollback),
        num(r.projecao_com_rollback),
        janelas.join(","),
        plano.join(",")
    )
}
