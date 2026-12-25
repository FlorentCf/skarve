//! Buckets of Google Cloud Storage. Settings and keys are looked for where the programs of Google
//! do that.
use super::{
    Place, Setup,
    keys::{Keys, Kind, Question, Settings, read_file, read_json, run, token_of},
    signature::Moment,
};
use anyhow::{Context, Result, anyhow, ensure};
use base64::{Engine, prelude::BASE64_STANDARD, prelude::BASE64_URL_SAFE_NO_PAD};
use reqwest::Url;
use ring::{
    rand::SystemRandom,
    signature::{RSA_PKCS1_SHA256, RsaKeyPair},
};
use serde::Deserialize;
use serde_json::json;
use std::path::{Path, PathBuf};

pub(super) const NAMES: [&str; 14] = [
    "GOOGLE_APPLICATION_CREDENTIALS",
    "CLOUDSDK_CONFIG",
    "APPDATA",
    "CLOUDSDK_AUTH_ACCESS_TOKEN",
    "GOOGLE_OAUTH_ACCESS_TOKEN",
    "GOOGLE_CLOUD_QUOTA_PROJECT",
    "STORAGE_EMULATOR_HOST",
    "GCE_METADATA_HOST",
    "NO_GCE_CHECK",
    // These are of GDAL.
    "GS_ACCESS_KEY_ID",
    "GS_SECRET_ACCESS_KEY",
    "GS_NO_SIGN_REQUEST",
    "GS_USER_PROJECT",
    "PATH",
];

/// What a token is for.
const SCOPE: &str = "https://www.googleapis.com/auth/devstorage.read_only";

/// The file with the keys of the user, and whether somebody has chosen it.
fn file(settings: &Settings) -> (PathBuf, bool) {
    if let Some(chosen) = settings.get("GOOGLE_APPLICATION_CREDENTIALS") {
        return (chosen.into(), true);
    }
    let name = "application_default_credentials.json";
    let file = match (settings.get("CLOUDSDK_CONFIG"), settings.get("APPDATA")) {
        (Some(folder), _) => Path::new(folder).join(name),
        (None, Some(folder)) if cfg!(windows) => Path::new(folder).join("gcloud").join(name),
        _ => settings.at_home(&format!(".config/gcloud/{name}")),
    };
    (file, false)
}

pub(super) fn files(settings: &Settings) -> Vec<PathBuf> {
    vec![file(settings).0]
}

/// What such a file has, for all kinds of users.
#[derive(Default, Deserialize)]
#[serde(default)]
struct User {
    #[serde(rename = "type")]
    kind: String,
    token_uri: String,
    // A program.
    client_email: String,
    private_key: String,
    private_key_id: String,
    // A person.
    client_id: String,
    client_secret: String,
    refresh_token: String,
}

impl User {
    fn token_server(&self) -> &str {
        match self.token_uri.is_empty() {
            true => "https://oauth2.googleapis.com/token",
            false => &self.token_uri,
        }
    }

    /// Get a token, which works for an hour.
    fn token(&self, from: &str) -> Result<Keys> {
        let ticket;
        let fields = match &self.kind[..] {
            "service_account" => {
                ticket = self.ticket(Moment::now())?;
                let grant = "urn:ietf:params:oauth:grant-type:jwt-bearer";
                vec![("grant_type", grant), ("assertion", &ticket[..])]
            }
            "authorized_user" => vec![
                ("grant_type", "refresh_token"),
                ("client_id", &self.client_id),
                ("client_secret", &self.client_secret),
                ("refresh_token", &self.refresh_token),
            ],
            // Others are for computers at other companies, or for users who act for each other.
            other => {
                let arguments = ["auth", "application-default", "print-access-token"];
                let program = if cfg!(windows) {
                    "gcloud.cmd"
                } else {
                    "gcloud"
                };
                let found = run(program, &arguments);
                let found = found.with_context(|| {
                    format!("only the program `gcloud` knows what to do with {other:?}")
                })?;
                let token = found.trim().to_owned();
                ensure!(!token.is_empty(), "the program `gcloud` gives no token");
                let mut keys = Keys::new(Kind::Token(token), from);
                keys.until = Some(Moment::now().after(1800));
                return Ok(keys);
            }
        };
        let answer = Question::post(self.token_server(), &fields)?.ask()?;
        ensure!(
            answer.status.is_success(),
            "Google does not accept it (HTTP {}); `gcloud auth application-default login` can make a new one",
            answer.status
        );
        token_of(&answer.text, from)
    }

    /// A request for a token, with the signature of a program.
    fn ticket(&self, now: Moment) -> Result<String> {
        let part = |value: serde_json::Value| BASE64_URL_SAFE_NO_PAD.encode(value.to_string());
        let head = part(json!({"alg": "RS256", "typ": "JWT", "kid": self.private_key_id}));
        let body = part(json!({
            "iss": self.client_email,
            "scope": SCOPE,
            "aud": self.token_server(),
            "iat": now.seconds,
            "exp": now.seconds + 3600,
        }));
        let text = format!("{head}.{body}");
        let lines = self.private_key.lines().map(str::trim);
        let key: String = lines.filter(|line| !line.starts_with("-----")).collect();
        let key = BASE64_STANDARD.decode(key).ok();
        let key = key.and_then(|key| RsaKeyPair::from_pkcs8(&key).ok());
        let key = key.context("its `private_key` is not valid")?;
        let mut signature = vec![0; key.public().modulus_len()];
        key.sign(
            &RSA_PKCS1_SHA256,
            &SystemRandom::new(),
            text.as_bytes(),
            &mut signature,
        )
        .map_err(|_| anyhow!("its `private_key` cannot sign"))?;
        Ok(format!(
            "{text}.{}",
            BASE64_URL_SAFE_NO_PAD.encode(signature)
        ))
    }
}

pub(super) struct Google {
    settings: Settings,
}

impl Google {
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }
}

impl Setup for Google {
    fn address(&self, place: &Place, _: &str) -> Result<Url> {
        // This is a program for tests.
        let own = self.settings.get("STORAGE_EMULATOR_HOST");
        let own = own.map(|host| match host.contains("://") {
            true => host.to_owned(),
            false => format!("http://{host}"),
        });
        let server = own.as_deref().unwrap_or("https://storage.googleapis.com");
        place.at(&format!(
            "{}/{}",
            server.trim_end_matches('/'),
            place.bucket
        ))
    }

    fn region(&self) -> String {
        "auto".to_owned()
    }

    fn headers(&self) -> Vec<(&'static str, String)> {
        let payer = self
            .settings
            .first(&["GS_USER_PROJECT", "GOOGLE_CLOUD_QUOTA_PROJECT"]);
        payer
            .map(|payer| ("x-goog-user-project", payer.to_owned()))
            .into_iter()
            .collect()
    }

    fn keys(&self, _: &str) -> Result<Option<Keys>> {
        let get = |name: &str| self.settings.get(name).map(str::to_owned);
        if self.settings.is_on("GS_NO_SIGN_REQUEST") == Some(true) {
            return Ok(None);
        }
        if let Some((id, secret)) = get("GS_ACCESS_KEY_ID").zip(get("GS_SECRET_ACCESS_KEY")) {
            let kind = Kind::Pair {
                id,
                secret,
                token: None,
            };
            return Ok(Some(Keys::new(kind, "the keys in GS_ACCESS_KEY_ID")));
        }
        for name in ["CLOUDSDK_AUTH_ACCESS_TOKEN", "GOOGLE_OAUTH_ACCESS_TOKEN"] {
            if let Some(token) = get(name) {
                return Ok(Some(Keys::new(
                    Kind::Token(token),
                    format!("the token in {name}"),
                )));
            }
        }
        let (file, is_chosen) = file(&self.settings);
        if !is_chosen && !file.exists() {
            return Ok(None);
        }
        let text = read_file(&file)?;
        let shown = file.display();
        let user = read_json::<User>(&text).with_context(|| format!("cannot use {shown}"))?;
        let from = match user.client_email.is_empty() {
            true => "the login of `gcloud auth application-default login`".to_owned(),
            false => format!("the keys of {}", user.client_email),
        };
        let keys = user.token(&from);
        keys.with_context(|| format!("cannot use {shown}"))
            .map(Some)
    }

    fn keys_of_computer(&self) -> Result<Option<Keys>> {
        let is_off = |name: &str| self.settings.is_on(name) == Some(true);
        if is_off("GS_NO_SIGN_REQUEST") || is_off("NO_GCE_CHECK") {
            return Ok(None);
        }
        let server = self
            .settings
            .get("GCE_METADATA_HOST")
            .unwrap_or("metadata.google.internal");
        let path = "computeMetadata/v1/instance/service-accounts/default/token";
        let question = Question::get(&format!("http://{server}/{path}"))?.to_somebody_near();
        // Elsewhere, nobody answers, or somebody else.
        match question.with("metadata-flavor", "Google")?.ask() {
            Ok(answer) if answer.status.is_success() => {
                Ok(token_of(&answer.text, "the keys of this computer").ok())
            }
            _ => Ok(None),
        }
    }

    fn advice(&self) -> &'static str {
        "`gcloud auth application-default login` can make some, or GOOGLE_APPLICATION_CREDENTIALS can name a file that has them."
    }
}
