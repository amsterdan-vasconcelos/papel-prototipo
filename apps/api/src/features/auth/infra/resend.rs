use crate::features::auth::app::interfaces::VerificationEmail;
use anyhow::{Result, anyhow};
use serde::Serialize;

pub struct ResendVerificationEmail {
    client: reqwest::Client,
    api_key: Option<String>,
    from: Option<String>,
    web_url: String,
}

impl ResendVerificationEmail {
    pub fn from_env() -> Self {
        Self {
            client: reqwest::Client::new(),
            api_key: setting("RESEND_API_KEY"),
            from: setting("RESEND_FROM_EMAIL"),
            web_url: setting("FLUXO_WEB_URL").unwrap_or_else(|| "http://127.0.0.1:3000".to_owned()),
        }
    }
}

fn setting(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .filter(|value| !value.trim().is_empty())
}

#[derive(Serialize)]
struct Email<'a> {
    from: &'a str,
    to: [&'a str; 1],
    subject: &'a str,
    text: String,
}

#[async_trait::async_trait]
impl VerificationEmail for ResendVerificationEmail {
    async fn send(&self, email: &str, name: &str, token: &str) -> Result<()> {
        let api_key = self
            .api_key
            .as_deref()
            .ok_or_else(|| anyhow!("RESEND_API_KEY não configurada"))?;
        let from = self
            .from
            .as_deref()
            .ok_or_else(|| anyhow!("RESEND_FROM_EMAIL não configurado"))?;
        let link = format!(
            "{}/auth/verify?token={token}",
            self.web_url.trim_end_matches('/')
        );
        let text = format!("Olá, {name}. Confirme seu email para ativar sua conta: {link}");
        let response = self
            .client
            .post("https://api.resend.com/emails")
            .bearer_auth(api_key)
            .json(&Email {
                from,
                to: [email],
                subject: "Confirme seu email · Fluxo",
                text,
            })
            .send()
            .await?;
        if !response.status().is_success() {
            let status = response.status();
            let details = response.text().await.unwrap_or_default();
            return Err(anyhow!("Resend respondeu com HTTP {status}: {details}"));
        }
        Ok(())
    }
}
