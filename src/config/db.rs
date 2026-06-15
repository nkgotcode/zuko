use std::env;

/// Returns the Turso database URL from environment variable or default.
/// Set ZUKO_DB_URL to override the default.
pub fn get_turso_url() -> String {
    env::var("ZUKO_DB_URL")
        .unwrap_or_else(|_| "libsql://zuko-jaymgurav.aws-ap-south-1.turso.io".to_string())
}

/// Returns the Turso database token from environment variable.
pub fn get_turso_token() -> Result<String, env::VarError> {
    env::var("ZUKO_DB_TOKEN")
}
