use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct PortfolioAdmin {
    #[env("ADMIN_EMAIL")]
    pub email: Option<String>,
    #[env("ADMIN_PASSWORD_HASH")]
    pub password_hash: Option<String>,
}
