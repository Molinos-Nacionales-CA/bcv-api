use sha2::{Digest, Sha256};

pub const SCOPE_READ: &str = "rates:read";
pub const SCOPE_REFRESH: &str = "rates:refresh";

pub const ALL_SCOPES: [&str; 2] = [SCOPE_READ, SCOPE_REFRESH];

pub struct GeneratedKey {
    pub plaintext: String,
    pub prefix: String,
    pub last_four: String,
    pub hash: String,
}

/// Genera una key con 48 caracteres aleatorios y devuelve el texto plano solo para mostrarlo una vez.
pub fn generate() -> GeneratedKey {
    let secret = laravel::str::random(48);
    let plaintext = format!("bcv_{secret}");
    let prefix = format!("bcv_{}", &secret[..8]);
    let last_four = secret[secret.len() - 4..].to_owned();
    let hash = hash(&plaintext);

    GeneratedKey {
        plaintext,
        prefix,
        last_four,
        hash,
    }
}

/// Hash estable para buscar la key sin guardar el texto plano.
pub fn hash(key: &str) -> String {
    hex::encode(Sha256::digest(key.as_bytes()))
}

pub fn is_valid_scope(scope: &str) -> bool {
    ALL_SCOPES.contains(&scope)
}

pub fn parse_scopes(raw: &str) -> Result<Vec<&'static str>, String> {
    let mut scopes = Vec::new();

    for scope in raw
        .split(',')
        .map(str::trim)
        .filter(|scope| !scope.is_empty())
    {
        let matched = ALL_SCOPES
            .iter()
            .find(|candidate| **candidate == scope)
            .copied()
            .ok_or_else(|| format!("scope desconocido: {scope}"))?;

        if !scopes.contains(&matched) {
            scopes.push(matched);
        }
    }

    if scopes.is_empty() {
        return Err("indica al menos un scope: rates:read o rates:refresh".to_owned());
    }

    Ok(scopes)
}
