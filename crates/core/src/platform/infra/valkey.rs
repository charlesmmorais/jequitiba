//! Cliente mínimo do Valkey (RESP2) sobre o TLS interno do `crates/crypto`: TLS 1.3, só
//! `X25519MLKEM768` e mTLS SPIFFE (ADRs 0017, 0040 e 0044). Só `GET` e `SET … EX`, o que a
//! denylist de sessões usa. Sem crate de cliente: o `redis` traria outra pilha TLS, e a
//! superfície usada é pequena.

use std::time::Duration;

use jequitiba_crypto::tls::Connector;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

/// Tamanho máximo de valor lido.
const MAX_BULK: usize = 64 * 1024;

/// Erro do cache. Quem chama trata qualquer erro como "cache indisponível" e vai à fonte
/// de verdade (PostgreSQL).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CacheError {
    /// Rede, TLS ou tempo esgotado.
    #[error("valkey indisponível: {0}")]
    Unavailable(String),
    /// Resposta fora do protocolo ou erro do servidor.
    #[error("valkey: {0}")]
    Protocol(String),
}

/// Endereço e identidade do Valkey.
#[derive(Clone)]
pub struct ValkeyClient {
    host: String,
    port: u16,
    server_name: String,
    tls: Connector,
    timeout: Duration,
}

/// Resposta RESP2 que interessa aqui.
#[derive(Debug, PartialEq, Eq)]
enum Reply {
    Simple(String),
    Bulk(Option<Vec<u8>>),
    Integer(i64),
}

impl ValkeyClient {
    /// Cliente; cada comando abre uma conexão (suficiente no M0; *pool* quando houver
    /// carga que o justifique).
    #[must_use]
    pub fn new(
        host: &str,
        port: u16,
        server_name: &str,
        tls: Connector,
        timeout: Duration,
    ) -> Self {
        Self {
            host: host.to_owned(),
            port,
            server_name: server_name.to_owned(),
            tls,
            timeout,
        }
    }

    /// `GET key`.
    ///
    /// # Errors
    ///
    /// [`CacheError`] se o Valkey não responder ou responder fora do protocolo.
    pub async fn get(&self, key: &str) -> Result<Option<Vec<u8>>, CacheError> {
        match self.command(&[b"GET", key.as_bytes()]).await? {
            Reply::Bulk(v) => Ok(v),
            outra => Err(CacheError::Protocol(format!("GET: {outra:?}"))),
        }
    }

    /// `SET key value EX secs`.
    ///
    /// # Errors
    ///
    /// [`CacheError`] se o Valkey não responder ou recusar.
    pub async fn set_ex(&self, key: &str, value: &[u8], secs: u64) -> Result<(), CacheError> {
        let s = secs.max(1).to_string();
        match self
            .command(&[b"SET", key.as_bytes(), value, b"EX", s.as_bytes()])
            .await?
        {
            Reply::Simple(ok) if ok == "OK" => Ok(()),
            outra => Err(CacheError::Protocol(format!("SET: {outra:?}"))),
        }
    }

    /// `SET key value NX EX secs`: só grava se a chave não existir. Devolve se gravou.
    ///
    /// # Errors
    ///
    /// [`CacheError`] se o Valkey não responder ou recusar.
    pub async fn set_nx_ex(&self, key: &str, value: &[u8], secs: u64) -> Result<bool, CacheError> {
        let s = secs.max(1).to_string();
        match self
            .command(&[b"SET", key.as_bytes(), value, b"NX", b"EX", s.as_bytes()])
            .await?
        {
            Reply::Simple(ok) if ok == "OK" => Ok(true),
            Reply::Bulk(None) => Ok(false),
            outra => Err(CacheError::Protocol(format!("SET NX: {outra:?}"))),
        }
    }

    async fn command(&self, args: &[&[u8]]) -> Result<Reply, CacheError> {
        let fut = async {
            let stream = self
                .tls
                .connect(&self.host, self.port, &self.server_name)
                .await
                .map_err(|e| CacheError::Unavailable(e.to_string()))?;
            let mut io = BufReader::new(stream);
            io.get_mut()
                .write_all(&encode(args))
                .await
                .map_err(|e| CacheError::Unavailable(e.to_string()))?;
            io.get_mut()
                .flush()
                .await
                .map_err(|e| CacheError::Unavailable(e.to_string()))?;
            read_reply(&mut io).await
        };
        tokio::time::timeout(self.timeout, fut)
            .await
            .map_err(|_| CacheError::Unavailable("tempo esgotado".into()))?
    }
}

fn encode(args: &[&[u8]]) -> Vec<u8> {
    let mut out = format!("*{}\r\n", args.len()).into_bytes();
    for a in args {
        out.extend_from_slice(format!("${}\r\n", a.len()).as_bytes());
        out.extend_from_slice(a);
        out.extend_from_slice(b"\r\n");
    }
    out
}

async fn read_line<R: AsyncBufReadExt + Unpin>(io: &mut R) -> Result<String, CacheError> {
    let mut linha = Vec::new();
    // Limita a linha: `take` impede que um servidor sem `\n` esgote a memória.
    let n = (&mut *io)
        .take(1024)
        .read_until(b'\n', &mut linha)
        .await
        .map_err(|e| CacheError::Unavailable(e.to_string()))?;
    if n == 0 || !linha.ends_with(b"\r\n") {
        return Err(CacheError::Protocol("linha incompleta".into()));
    }
    linha.truncate(linha.len() - 2);
    String::from_utf8(linha).map_err(|_| CacheError::Protocol("linha fora de UTF-8".into()))
}

async fn read_reply<R: AsyncBufReadExt + Unpin>(io: &mut R) -> Result<Reply, CacheError> {
    let linha = read_line(io).await?;
    let (tipo, resto) = linha.split_at(linha.len().min(1));
    match tipo {
        "+" => Ok(Reply::Simple(resto.to_owned())),
        "-" => Err(CacheError::Protocol(resto.chars().take(80).collect())),
        ":" => resto
            .parse()
            .map(Reply::Integer)
            .map_err(|_| CacheError::Protocol("inteiro inválido".into())),
        "$" => {
            let n: i64 = resto
                .parse()
                .map_err(|_| CacheError::Protocol("tamanho inválido".into()))?;
            if n == -1 {
                return Ok(Reply::Bulk(None));
            }
            let n = usize::try_from(n)
                .ok()
                .filter(|n| *n <= MAX_BULK)
                .ok_or_else(|| CacheError::Protocol("valor grande demais".into()))?;
            let mut buf = vec![0u8; n + 2];
            io.read_exact(&mut buf)
                .await
                .map_err(|e| CacheError::Unavailable(e.to_string()))?;
            if !buf.ends_with(b"\r\n") {
                return Err(CacheError::Protocol("valor sem terminador".into()));
            }
            buf.truncate(n);
            Ok(Reply::Bulk(Some(buf)))
        }
        _ => Err(CacheError::Protocol("tipo de resposta não esperado".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::{CacheError, Reply, encode, read_reply};

    async fn le(bytes: &[u8]) -> Result<Reply, CacheError> {
        let mut r = tokio::io::BufReader::new(bytes);
        read_reply(&mut r).await
    }

    #[test]
    fn codifica_comando_binario() {
        assert_eq!(
            encode(&[b"SET", b"k\r\n", b"1"]),
            b"*3\r\n$3\r\nSET\r\n$3\r\nk\r\n\r\n$1\r\n1\r\n"
        );
    }

    #[tokio::test]
    async fn le_respostas_e_recusa_as_malformadas() {
        assert_eq!(le(b"+OK\r\n").await, Ok(Reply::Simple("OK".into())));
        assert_eq!(le(b":3\r\n").await, Ok(Reply::Integer(3)));
        assert_eq!(le(b"$-1\r\n").await, Ok(Reply::Bulk(None)));
        assert_eq!(
            le(b"$1\r\n1\r\n").await,
            Ok(Reply::Bulk(Some(b"1".to_vec())))
        );
        assert!(le(b"-ERR nao\r\n").await.is_err());
        assert!(le(b"$999999999\r\n").await.is_err());
        assert!(le(b"$2\r\n1\r\n").await.is_err());
        assert!(le(b"+OK").await.is_err());
        assert!(le(&[b'+'; 5000]).await.is_err());
    }
}
