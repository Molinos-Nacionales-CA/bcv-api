use laravel::http::client;
use laravel::time::ToSpan;

use crate::config::Bcv;

#[derive(Debug, thiserror::Error)]
pub enum BcvError {
    #[error("No se pudo conectar con el BCV: {0}")]
    Connection(String),
    #[error("El BCV respondió con estado {0}")]
    Http(u16),
    #[error("No se pudo interpretar la página del BCV: {0}")]
    Parse(String),
}

pub async fn fetch_html() -> Result<String, BcvError> {
    let config = laravel::config();
    let bcv = config.section::<Bcv>();

    match fetch(bcv, bcv.tls_insecure).await {
        Ok(html) => Ok(html),
        Err(BcvError::Connection(message))
            if !bcv.tls_insecure && message.to_lowercase().contains("certificate") =>
        {
            tracing::warn!(
                error = %message,
                "la cadena TLS del BCV no validó; se reintenta sin verificación para esta petición"
            );

            fetch(bcv, true).await
        }
        Err(error) => Err(error),
    }
}

async fn fetch(bcv: &Bcv, insecure: bool) -> Result<String, BcvError> {
    let mut request = client::get(bcv.url.clone())
        .user_agent("bcv-api/1.0 (+https://github.com/Molinos-Nacionales-CA/bcv-api)")
        .timeout(bcv.timeout)
        .retry(bcv.retry_times, 500.milliseconds());

    if insecure {
        request =
            request.configure_transport(|transport| transport.danger_accept_invalid_certs(true));
    }

    let response = request
        .await
        .map_err(|error| BcvError::Connection(error.to_string()))?;

    if !response.successful() {
        return Err(BcvError::Http(response.status().as_u16()));
    }

    Ok(response.text().to_string())
}
