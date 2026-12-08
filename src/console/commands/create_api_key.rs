use laravel::console::{Console, clap};
use laravel::model::create;
use laravel::time::ToSpan;

use crate::auth::api_key;

#[derive(clap::Parser)]
#[command(name = "bcv:key:create")]
pub struct CreateApiKey {
    #[arg(long)]
    name: Option<String>,

    #[arg(long, default_value = "rates:read")]
    scopes: String,

    #[arg(long)]
    days: Option<i64>,
}

#[laravel::console::command]
impl CreateApiKey {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let name = match self.name {
            Some(name) => name,
            None => console.ask("Nombre de la API key: ").await?,
        };

        let scopes =
            api_key::parse_scopes(&self.scopes).map_err(|error| laravel::Error::msg(error))?;

        if self.days.is_some_and(|days| days <= 0) {
            return Err(laravel::Error::msg("--days debe ser mayor que cero."));
        }

        let expires_at = self.days.map(|days| laravel::now() + days.days());

        let api_key::GeneratedKey {
            plaintext,
            prefix,
            last_four,
            hash,
        } = api_key::generate();

        create!(crate::models::ApiKey {
            name,
            key_prefix: prefix,
            last_four,
            key_hash: hash,
            scopes: scopes.join(","),
            expires_at,
        })
        .await?;

        console.success("API key creada. Guárdala ahora; no se volverá a mostrar:");
        console.line(plaintext);

        Ok(())
    }
}
