use crate::http::handlers::welcome;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

pub async fn callback(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    let profile = social::user(provider).await?;

    tracing::info!(profile.name);

    Ok(redirect!(welcome::show).with("status", profile.name))
}
