use laravel::config::Section;
use laravel::time::ExactDuration;

/// Configuración de la consulta al Banco Central de Venezuela.
#[derive(Clone, Section)]
pub struct Bcv {
    /// URL de la página de tasas del BCV.
    #[env("BCV_URL", default = "https://www.bcv.org.ve/")]
    pub url: String,

    /// Tiempo máximo de espera de la petición HTTP.
    #[env("BCV_TIMEOUT", seconds, default = 10)]
    pub timeout: ExactDuration,

    /// Número de reintentos ante errores de conexión o respuestas no exitosas.
    #[env("BCV_RETRY_TIMES", default = 2)]
    pub retry_times: u32,

    /// Horas tras las cuales una tasa se considera desactualizada.
    #[env("BCV_STALE_AFTER_HOURS", default = 72)]
    pub stale_after_hours: i64,

    /// Desactiva la verificación TLS únicamente para la petición al BCV.
    #[env("BCV_TLS_INSECURE", default = false)]
    pub tls_insecure: bool,
}
