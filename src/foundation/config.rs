use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct ApiConfig {
    #[env("API_VERSION", default = "v1")]
    pub version: String,
    #[env("API_TOKEN_TTL_DAYS", default = 30)]
    pub token_ttl_days: u32,
}
