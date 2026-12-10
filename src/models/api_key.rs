use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ApiKey {
    pub id: i64,
    pub name: String,
    pub key_prefix: String,
    pub last_four: String,
    pub key_hash: String,
    pub scopes: String,
    pub last_used_at: Option<Timestamp>,
    pub last_used_ip: Option<String>,
    pub expires_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub rotated_at: Option<Timestamp>,
    pub created_by: Option<i64>,
    pub revoked_by: Option<i64>,
    pub rotated_by: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ApiKey {
    pub fn can(&self, scope: &str) -> bool {
        self.scopes
            .split(',')
            .map(str::trim)
            .any(|candidate| candidate == scope)
    }

    pub fn is_revoked(&self) -> bool {
        self.revoked_at.is_some()
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at
            .is_some_and(|expires_at| expires_at <= laravel::now().into())
    }

    pub fn is_active(&self) -> bool {
        !self.is_revoked() && !self.is_expired()
    }

    pub fn status(&self) -> &'static str {
        if self.is_revoked() {
            "Revocada"
        } else if self.is_expired() {
            "Expirada"
        } else {
            "Activa"
        }
    }

    pub fn display_key(&self) -> String {
        format!("{}…{}", self.key_prefix, self.last_four)
    }

    pub fn scopes_label(&self) -> String {
        let mut labels = Vec::new();

        if self.can("rates:read") {
            labels.push("Lectura");
        }

        if self.can("rates:refresh") {
            labels.push("Actualización");
        }

        if labels.is_empty() {
            "Sin permisos".to_owned()
        } else {
            labels.join(", ")
        }
    }
}
