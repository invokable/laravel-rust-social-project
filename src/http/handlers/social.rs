use crate::http::handlers::welcome;
use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

/// Demo only: no Laravel authentication and no user registration.
/// The profile is flashed to the session once and shown on the welcome page.
pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

pub async fn callback(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    let provider_name = format!("{provider:?}").to_lowercase();
    let profile = social::user(provider).await?;

    let profile = serde_json::json!({
        "provider": provider_name,
        "id": profile.id,
        "name": profile.name,
        "nickname": profile.nickname,
        "email": profile.email.as_ref().map(|email| email.address.clone()),
        "emailVerified": profile.email.as_ref().map(|email| email.verified),
        "avatar": profile.avatar,
    });

    Ok(redirect!(welcome::show).with("profile", profile.to_string()))
}
