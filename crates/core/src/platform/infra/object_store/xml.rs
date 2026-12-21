//! Leitura mínima das respostas XML do S3: texto de elementos folha sem atributos. Não
//! é um analisador XML geral; basta para os poucos campos que a porta lê (`Code`, `Mode`,
//! `RetainUntilDate`, `Status`, `VersionId`, `Key`).

/// Texto do primeiro elemento `<tag>…</tag>` de `xml`, com as entidades decodificadas.
pub(crate) fn first_text(xml: &[u8], tag: &str) -> Option<String> {
    let s = std::str::from_utf8(xml).ok()?;
    texts(s, tag).into_iter().next()
}

/// Textos de todos os elementos `<tag>…</tag>`.
pub(crate) fn texts(s: &str, tag: &str) -> Vec<String> {
    blocks(s, tag).into_iter().filter_map(decode).collect()
}

/// Conteúdo bruto de todos os elementos `<tag>…</tag>`, sem decodificar.
pub(crate) fn blocks<'a>(s: &'a str, tag: &str) -> Vec<&'a str> {
    let abre = format!("<{tag}>");
    let fecha = format!("</{tag}>");
    let mut out = Vec::new();
    let mut resto = s;
    while let Some(i) = resto.find(&abre) {
        let depois = &resto[i + abre.len()..];
        let Some(j) = depois.find(&fecha) else { break };
        out.push(&depois[..j]);
        resto = &depois[j + fecha.len()..];
    }
    out
}

fn decode(t: &str) -> Option<String> {
    if t.contains('<') {
        return None;
    }
    let mut out = String::with_capacity(t.len());
    let mut resto = t;
    while let Some(i) = resto.find('&') {
        out.push_str(&resto[..i]);
        let fim = resto[i..].find(';')?;
        let ent = &resto[i + 1..i + fim];
        out.push(match ent {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let n = ent.strip_prefix("#x").map_or_else(
                    || ent.strip_prefix('#').and_then(|d| d.parse::<u32>().ok()),
                    |h| u32::from_str_radix(h, 16).ok(),
                )?;
                char::from_u32(n)?
            }
        });
        resto = &resto[i + fim + 1..];
    }
    out.push_str(resto);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::{blocks, first_text, texts};

    #[test]
    fn le_folhas_e_entidades() {
        let x = b"<?xml version=\"1.0\"?><Error><Code>AccessDenied</Code><Message>a &amp; b &#34;c&#34; &#x41;</Message></Error>";
        assert_eq!(first_text(x, "Code").as_deref(), Some("AccessDenied"));
        assert_eq!(first_text(x, "Message").as_deref(), Some("a & b \"c\" A"));
        assert_eq!(first_text(x, "Nada"), None);
        assert_eq!(first_text(b"<Code>a &bogus; b</Code>", "Code"), None);
        assert_eq!(first_text(b"<Code>sem fim", "Code"), None);
    }

    #[test]
    fn varios_blocos() {
        let s = "<L><Version><Key>a</Key></Version><DeleteMarker><Key>b</Key></DeleteMarker><Version><Key>c</Key></Version></L>";
        let v = blocks(s, "Version");
        assert_eq!(v.len(), 2);
        assert_eq!(texts(v[1], "Key"), ["c"]);
        assert_eq!(texts(s, "Key"), ["a", "b", "c"]);
    }
}
