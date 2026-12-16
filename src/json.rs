//! JSON mínimo (só std): escapar strings e extrair o objeto "respostas".

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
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
    out
}
pub fn aspas(s: &str) -> String { format!("\"{}\"", escapar(s)) }

struct Leitor { chars: Vec<char>, pos: usize }
impl Leitor {
    fn pular_espacos(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() { self.pos += 1; }
    }
    fn espiar(&mut self) -> Option<char> { self.pular_espacos(); self.chars.get(self.pos).copied() }
    fn string(&mut self) -> Result<String, String> {
        self.pular_espacos();
        if self.chars.get(self.pos) != Some(&'"') { return Err("esperava string JSON".into()); }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos]; self.pos += 1;
            match c {
                '"' => return Ok(out),
                '\\' => {
                    let e = *self.chars.get(self.pos).ok_or("escape incompleto")?; self.pos += 1;
                    match e {
                        'n' => out.push('\n'), 't' => out.push('\t'), 'r' => out.push('\r'),
                        '"' => out.push('"'), '\\' => out.push('\\'), '/' => out.push('/'),
                        'u' => {
                            let hex: String = self.chars[self.pos..self.pos + 4].iter().collect();
                            self.pos += 4;
                            let n = u32::from_str_radix(&hex, 16).map_err(|_| "escape \\u inválido")?;
                            out.push(char::from_u32(n).ok_or("escape \\u inválido")?);
                        }
                        _ => return Err(format!("escape desconhecido: \\{e}")),
                    }
                }
                c => out.push(c),
            }
        }
        Err("string JSON sem fechamento".into())
    }
}

/// Extrai pares id→resposta do objeto "respostas" (ou do objeto raiz).
/// Valor pode ser texto da opção ou índice 0–3 (vira "#índice").
pub fn extrair_respostas(texto: &str) -> Result<Vec<(u32, String)>, String> {
    let inicio = texto.find("\"respostas\"").map(|i| i + 11).unwrap_or(0);
    let mut l = Leitor { chars: texto[inicio..].chars().collect(), pos: 0 };
    // avança até a primeira '{' do objeto de respostas
    while l.pos < l.chars.len() && l.chars[l.pos] != '{' { l.pos += 1; }
    if l.pos >= l.chars.len() { return Err("objeto de respostas não encontrado".into()); }
    l.pos += 1;
    let mut pares = Vec::new();
    loop {
        match l.espiar() {
            Some('}') => { l.pos += 1; break; }
            Some(',') => { l.pos += 1; }
            Some('"') => {
                let chave = l.string()?;
                if l.espiar() != Some(':') { return Err("esperava ':' após a chave".into()); }
                l.pos += 1;
                let id: u32 = chave.parse().map_err(|_| format!("id inválido: {chave}"))?;
                match l.espiar() {
                    Some('"') => pares.push((id, l.string()?)),
                    Some(c) if c.is_ascii_digit() => {
                        let mut n = String::new();
                        while l.pos < l.chars.len() && l.chars[l.pos].is_ascii_digit() {
                            n.push(l.chars[l.pos]); l.pos += 1;
                        }
                        pares.push((id, format!("#{n}")));
                    }
                    _ => return Err("resposta deve ser texto ou índice".into()),
                }
            }
            _ => return Err("JSON de respostas malformado".into()),
        }
    }
    if pares.is_empty() { return Err("nenhuma resposta no objeto".into()); }
    Ok(pares)
}
