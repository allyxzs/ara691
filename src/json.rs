//! JSON genérico próprio (só stdlib, zero crates): objetos, arrays,
//! strings com escapes (incl. pares de substituição \uXXXX), números,
//! bool e null — parser recursivo + serialização + escape.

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
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn bool(&self) -> Option<bool> {
        match self {
            Valor::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn texto(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

pub fn serializar(v: &Valor) -> String {
    match v {
        Valor::Nulo => "null".to_string(),
        Valor::Bool(b) => b.to_string(),
        Valor::Numero(n) => {
            if n.fract() == 0.0 && n.abs() < 1e15 {
                format!("{}", *n as i64)
            } else {
                format!("{n}")
            }
        }
        Valor::Texto(s) => texto(s),
        Valor::Lista(l) => {
            let itens: Vec<String> = l.iter().map(serializar).collect();
            format!("[{}]", itens.join(","))
        }
        Valor::Objeto(pares) => {
            let itens: Vec<String> = pares
                .iter()
                .map(|(k, v)| format!("{}:{}", texto(k), serializar(v)))
                .collect();
            format!("{{{}}}", itens.join(","))
        }
    }
}

struct Parser {
    chars: Vec<char>,
    i: usize,
}

impl Parser {
    fn pular(&mut self) {
        while self.i < self.chars.len() && self.chars[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn espiar(&self) -> Option<char> {
        self.chars.get(self.i).copied()
    }
    fn esperar(&mut self, c: char) -> Result<(), String> {
        self.pular();
        if self.espiar() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("esperado '{c}' na posição {}", self.i))
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        let resto: String = self.chars.iter().skip(self.i).take(palavra.len()).collect();
        if resto == palavra {
            self.i += palavra.len();
            Ok(valor)
        } else {
            Err(format!("valor inválido na posição {}", self.i))
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        let hex: String = self.chars.iter().skip(self.i).take(4).collect();
        if hex.len() < 4 {
            return Err("escape \\u incompleto".to_string());
        }
        let n = u32::from_str_radix(&hex, 16).map_err(|_| "escape \\u inválido".to_string())?;
        self.i += 4;
        Ok(n)
    }
    fn ler_texto(&mut self) -> Result<String, String> {
        if self.espiar() != Some('"') {
            return Err(format!("esperado texto na posição {}", self.i));
        }
        self.i += 1;
        let mut s = String::new();
        loop {
            let c = self.espiar().ok_or("texto não fechado")?;
            self.i += 1;
            match c {
                '"' => return Ok(s),
                '\\' => {
                    let e = self.espiar().ok_or("escape incompleto")?;
                    self.i += 1;
                    match e {
                        '"' => s.push('"'),
                        '\\' => s.push('\\'),
                        '/' => s.push('/'),
                        'b' => s.push('\u{08}'),
                        'f' => s.push('\u{0c}'),
                        'n' => s.push('\n'),
                        'r' => s.push('\r'),
                        't' => s.push('\t'),
                        'u' => {
                            let n = self.hex4()?;
                            if (0xD800..0xDC00).contains(&n) {
                                // par de substituição: espera \uDC00–\uDFFF
                                if self.espiar() == Some('\\')
                                    && self.chars.get(self.i + 1) == Some(&'u')
                                {
                                    self.i += 2;
                                    let baixo = self.hex4()?;
                                    if (0xDC00..0xE000).contains(&baixo) {
                                        let cp = 0x10000 + ((n - 0xD800) << 10) + (baixo - 0xDC00);
                                        s.push(char::from_u32(cp).unwrap_or('�'));
                                    } else {
                                        s.push('�');
                                    }
                                } else {
                                    s.push('�');
                                }
                            } else {
                                s.push(char::from_u32(n).unwrap_or('�'));
                            }
                        }
                        outro => return Err(format!("escape inválido: \\{outro}")),
                    }
                }
                c if (c as u32) < 0x20 => {
                    return Err("caractere de controle sem escape em texto".to_string())
                }
                c => s.push(c),
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.i;
        if self.espiar() == Some('-') {
            self.i += 1;
        }
        let mut digitos = 0;
        while matches!(self.espiar(), Some(c) if c.is_ascii_digit()) {
            self.i += 1;
            digitos += 1;
        }
        if self.espiar() == Some('.') {
            self.i += 1;
            let mut frac = 0;
            while matches!(self.espiar(), Some(c) if c.is_ascii_digit()) {
                self.i += 1;
                frac += 1;
            }
            if frac == 0 {
                return Err("número com '.' sem dígitos".to_string());
            }
        }
        if matches!(self.espiar(), Some('e') | Some('E')) {
            self.i += 1;
            if matches!(self.espiar(), Some('+') | Some('-')) {
                self.i += 1;
            }
            let mut exp = 0;
            while matches!(self.espiar(), Some(c) if c.is_ascii_digit()) {
                self.i += 1;
                exp += 1;
            }
            if exp == 0 {
                return Err("número com expoente vazio".to_string());
            }
        }
        if digitos == 0 {
            return Err(format!("valor inválido na posição {inicio}"));
        }
        let bruto: String = self.chars[inicio..self.i].iter().collect();
        bruto
            .parse::<f64>()
            .map(Valor::Numero)
            .map_err(|_| format!("número inválido: {bruto}"))
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.pular();
        match self.espiar() {
            Some('{') => {
                self.i += 1;
                let mut pares = Vec::new();
                self.pular();
                if self.espiar() == Some('}') {
                    self.i += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    self.pular();
                    let chave = self.ler_texto()?;
                    self.esperar(':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    self.pular();
                    match self.espiar() {
                        Some(',') => self.i += 1,
                        Some('}') => {
                            self.i += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err(format!("esperado ',' ou '}}' na posição {}", self.i)),
                    }
                }
            }
            Some('[') => {
                self.i += 1;
                let mut itens = Vec::new();
                self.pular();
                if self.espiar() == Some(']') {
                    self.i += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    self.pular();
                    match self.espiar() {
                        Some(',') => self.i += 1,
                        Some(']') => {
                            self.i += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err(format!("esperado ',' ou ']' na posição {}", self.i)),
                    }
                }
            }
            Some('"') => Ok(Valor::Texto(self.ler_texto()?)),
            Some('t') => self.literal("true", Valor::Bool(true)),
            Some('f') => self.literal("false", Valor::Bool(false)),
            Some('n') => self.literal("null", Valor::Nulo),
            Some(_) => self.numero(),
            None => Err("fim inesperado do JSON".to_string()),
        }
    }
}

/// Analisa um documento JSON completo; lixo depois do valor é erro.
pub fn parse(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser {
        chars: entrada.chars().collect(),
        i: 0,
    };
    let v = p.valor()?;
    p.pular();
    if p.i != p.chars.len() {
        return Err(format!("conteúdo extra depois do JSON na posição {}", p.i));
    }
    Ok(v)
}
