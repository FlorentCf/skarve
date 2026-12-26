//! Containers of Azure Blob Storage. Settings and keys are looked for where the programs of
//! Microsoft do that.
use super::{
    Place, Setup,
    keys::{Keys, Kind, Question, Settings, read_file, read_json, run, secret_value, token_of},
    signature::{Moment, hmac},
};
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine, prelude::BASE64_STANDARD};
use percent_encoding::percent_decode_str;
use reqwest::{
    Method, Url,
    header::{
        AUTHORIZATION, CONTENT_ENCODING, CONTENT_LANGUAGE, CONTENT_LENGTH, CONTENT_TYPE, DATE,
        HeaderMap, HeaderName, HeaderValue, IF_MATCH, IF_MODIFIED_SINCE, IF_NONE_MATCH,
        IF_UNMODIFIED_SINCE, RANGE,
    },
};
use serde_json::Value;
use std::path::PathBuf;

pub(super) const NAMES: [&str; 20] = [
    "AZURE_STORAGE_ACCOUNT",
    "AZURE_STORAGE_ACCOUNT_NAME",
    "AZURE_STORAGE_KEY",
    "AZURE_STORAGE_ACCOUNT_KEY",
    "AZURE_STORAGE_ACCESS_KEY",
    "AZURE_STORAGE_SAS_TOKEN",
    "AZURE_STORAGE_CONNECTION_STRING",
    "AZURE_STORAGE_ACCESS_TOKEN",
    "AZURE_NO_SIGN_REQUEST",
    "AZURE_TENANT_ID",
    "AZURE_CLIENT_ID",
    "AZURE_CLIENT_SECRET",
    "AZURE_FEDERATED_TOKEN_FILE",
    "AZURE_AUTHORITY_HOST",
    "AZURE_POD_IDENTITY_AUTHORITY_HOST",
    "AZURE_CONFIG_DIR",
    "IDENTITY_ENDPOINT",
    "IDENTITY_HEADER",
    "PATH",
    "HOME",
];

const ACCOUNT: [&str; 2] = ["AZURE_STORAGE_ACCOUNT", "AZURE_STORAGE_ACCOUNT_NAME"];
const ACCOUNT_KEY: [&str; 3] = [
    "AZURE_STORAGE_KEY",
    "AZURE_STORAGE_ACCOUNT_KEY",
    "AZURE_STORAGE_ACCESS_KEY",
];
/// How servers have to read requests. Older ways have tags of versions without quotes.
const VERSION: &str = "2021-12-02";
/// What tokens are for.
const RESOURCE: &str = "https://storage.azure.com/";

pub(super) fn files(_: &Settings) -> Vec<PathBuf> {
    Vec::new()
}

/// Find storage account, container and name of a file in what an address has after its beginning:
/// `container/name`, `container@account.dfs.core.windows.net/name`, or
/// `account.blob.core.windows.net/container/name`.
pub(super) fn parts(first: &str, rest: &str, setup: &Azure) -> Result<[String; 3]> {
    let (server, container, name) = match first.split_once('@') {
        Some((container, server)) => (Some(server), container, rest),
        None if first.contains(".blob.") || first.contains(".dfs.") => {
            let (container, name) = rest.split_once('/').unwrap_or((rest, ""));
            (Some(first), container, name)
        }
        None => (None, first, rest),
    };
    let account = match server {
        Some(server) => setup.account_at(server)?,
        None => {
            let own = setup.own_account().context(
                "the address does not say the storage account: set AZURE_STORAGE_ACCOUNT, or write \
                 az://container@account.blob.core.windows.net/file",
            )?;
            ensure!(
                !own.contains('.'),
                "{own:?} is not the name of a storage account"
            );
            own
        }
    };
    let is_name = |b: u8| b.is_ascii_alphanumeric() || b"-.".contains(&b);
    ensure!(
        !account.is_empty() && account.bytes().all(is_name),
        "{account:?} is not the name of a storage account"
    );
    Ok([account, container.to_owned(), name.to_owned()])
}

pub(super) struct Azure {
    settings: Settings,
}

impl Azure {
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }

    /// A part of the connection string, which is like `AccountName=a;AccountKey=b`.
    fn connection(&self, name: &str) -> Option<&str> {
        let all = self.settings.get("AZURE_STORAGE_CONNECTION_STRING")?;
        let mut parts = all.split(';').filter_map(|part| part.split_once('='));
        let (_, value) = parts.find(|(known, _)| known.trim().eq_ignore_ascii_case(name))?;
        Some(value.trim()).filter(|value| !value.is_empty())
    }

    /// The name of a storage account, or its server if that is not where most of them are.
    fn account_at(&self, server: &str) -> Result<String> {
        /// What the names of the servers of Microsoft end with. The last ones are for Fabric.
        const ENDS: [&str; 5] = [
            ".core.windows.net",
            ".core.chinacloudapi.cn",
            ".core.usgovcloudapi.net",
            ".storage.azure.net",
            ".fabric.microsoft.com",
        ];
        // The same account has several servers. This one is for files.
        let server = server.to_ascii_lowercase().replace(".dfs.", ".blob.");
        let own = self.connection("EndpointSuffix");
        let is_own =
            own.is_some_and(|end| server.ends_with(&format!(".{}", end.to_ascii_lowercase())));
        // Others would get to see tokens.
        ensure!(
            is_own || ENDS.iter().any(|end| server.ends_with(end)),
            "{server} is not a server of Azure"
        );
        let account = server.strip_suffix(".blob.core.windows.net");
        Ok(account.unwrap_or(&server).to_owned())
    }

    /// The storage account that is meant if an address does not name one.
    fn own_account(&self) -> Option<String> {
        let own = self.settings.first(&ACCOUNT);
        own.or_else(|| self.connection("AccountName"))
            .map(str::to_owned)
    }

    /// Ask Microsoft for a token.
    fn ask_authority(&self, fields: &[(&str, &str)], from: &str) -> Result<Keys> {
        let get = |name: &str| {
            let value = self.settings.get(name);
            value.with_context(|| format!("{name} is not set"))
        };
        let server = self.settings.get("AZURE_AUTHORITY_HOST");
        let server = server.unwrap_or("https://login.microsoftonline.com");
        let scheme = if server.contains("://") {
            ""
        } else {
            "https://"
        };
        let server = format!("{scheme}{}", server.trim_end_matches('/'));
        let url = format!("{server}/{}/oauth2/v2.0/token", get("AZURE_TENANT_ID")?);
        let scope = format!("{RESOURCE}.default");
        let mut fields = fields.to_vec();
        fields.extend([
            ("client_id", get("AZURE_CLIENT_ID")?),
            ("grant_type", "client_credentials"),
            ("scope", &scope),
        ]);
        let answer = Question::post(&url, &fields)?.ask()?;
        if !answer.status.is_success() {
            let read = read_json::<Value>(&answer.text).unwrap_or_default();
            let said = read["error_description"].as_str().unwrap_or_default();
            let said = said.lines().next().unwrap_or_default();
            bail!(
                "Microsoft does not accept {from} (HTTP {}): {said}",
                answer.status
            );
        }
        token_of(&answer.text, from)
    }

    /// A token for the program or computer that this is at Azure.
    fn token_of_computer(&self) -> Result<Option<Keys>> {
        let id = self.settings.get("AZURE_CLIENT_ID");
        let id = id
            .map(|id| format!("&client_id={}", super::encode(id)))
            .unwrap_or_default();
        let resource = super::encode(RESOURCE);
        let from = "the identity of this computer at Azure";
        let own = self
            .settings
            .get("IDENTITY_ENDPOINT")
            .zip(self.settings.get("IDENTITY_HEADER"));
        if let Some((server, header)) = own {
            let url = format!("{server}?api-version=2019-08-01&resource={resource}{id}");
            let answer = Question::get(&url)?
                .with("x-identity-header", header)?
                .ask()?;
            ensure!(
                answer.status.is_success(),
                "{from} gets no token (HTTP {})",
                answer.status
            );
            return token_of(&answer.text, from).map(Some);
        }
        let server = self.settings.get("AZURE_POD_IDENTITY_AUTHORITY_HOST");
        let server = server
            .unwrap_or("http://169.254.169.254")
            .trim_end_matches('/');
        let path = "metadata/identity/oauth2/token?api-version=2018-02-01";
        let question = Question::get(&format!("{server}/{path}&resource={resource}{id}"))?;
        // Elsewhere, nobody answers, or somebody else.
        Ok(
            match question.to_somebody_near().with("metadata", "true")?.ask() {
                Ok(answer) if answer.status.is_success() => token_of(&answer.text, from).ok(),
                _ => None,
            },
        )
    }

    /// A token for the user who is logged in with the program `az`.
    fn token_of_program(&self) -> Option<Keys> {
        let program = if cfg!(windows) { "az.cmd" } else { "az" };
        let arguments = [
            "account",
            "get-access-token",
            "--output",
            "json",
            "--resource",
            RESOURCE,
        ];
        let found: Value = read_json(&run(program, &arguments).ok()?).ok()?;
        let token = found["accessToken"].as_str()?.to_owned();
        let mut keys = Keys::new(Kind::Token(token), "the login of `az login`");
        // Older versions of the program do not have this. The tokens work for more than an hour.
        let until = found["expires_on"]
            .as_u64()
            .map(|seconds| Moment { seconds });
        keys.until = until.or_else(|| Some(Moment::now().after(1800)));
        Some(keys)
    }
}

impl Setup for Azure {
    fn address(&self, place: &Place, _: &str) -> Result<Url> {
        let account = &place.account;
        let name = account.split('.').next().unwrap_or_default();
        let is_own = self
            .connection("AccountName")
            .is_some_and(|own| own.eq_ignore_ascii_case(name));
        let own = self.connection("BlobEndpoint").filter(|_| is_own);
        let server = match own {
            Some(server) => server.trim_end_matches('/').to_owned(),
            None if account.contains('.') => format!("https://{account}"),
            None => {
                let end = self.connection("EndpointSuffix").filter(|_| is_own);
                format!(
                    "https://{account}.blob.{}",
                    end.unwrap_or("core.windows.net")
                )
            }
        };
        place.at(&format!("{server}/{}", super::encode(&place.bucket)))
    }

    fn region(&self) -> String {
        String::new()
    }

    fn headers(&self) -> Vec<(&'static str, String)> {
        vec![("x-ms-version", VERSION.to_owned())]
    }

    fn keys(&self, account: &str) -> Result<Option<Keys>> {
        let settings = &self.settings;
        if settings.is_on("AZURE_NO_SIGN_REQUEST") == Some(true) {
            return Ok(None);
        }
        // The keys of one account are no use for others.
        let name = account.split('.').next().unwrap_or_default();
        let has_name = |own: Option<&str>| own.is_some_and(|own| own.eq_ignore_ascii_case(name));
        let account_key = |key: &str, from: &str| {
            let secret = BASE64_STANDARD.decode(key).ok();
            let secret = secret.with_context(|| format!("{from} is not valid"))?;
            let name = name.to_owned();
            anyhow::Ok(Some(Keys::new(Kind::Account { name, secret }, from)))
        };
        let signature = |query: &str, from: &str| {
            let query = query.trim_start_matches('?').to_owned();
            Ok(Some(Keys::new(Kind::Query(query), from)))
        };
        if has_name(settings.first(&ACCOUNT)) {
            if let Some(key) = settings.first(&ACCOUNT_KEY) {
                return account_key(key, "the key in AZURE_STORAGE_KEY");
            }
            if let Some(query) = settings.get("AZURE_STORAGE_SAS_TOKEN") {
                return signature(query, "the signature in AZURE_STORAGE_SAS_TOKEN");
            }
        }
        if has_name(self.connection("AccountName")) {
            let from = "what is in AZURE_STORAGE_CONNECTION_STRING";
            if let Some(key) = self.connection("AccountKey") {
                return account_key(key, from);
            }
            if let Some(query) = self.connection("SharedAccessSignature") {
                return signature(query, from);
            }
        }
        if let Some(token) = settings.get("AZURE_STORAGE_ACCESS_TOKEN") {
            let from = "the token in AZURE_STORAGE_ACCESS_TOKEN";
            return Ok(Some(Keys::new(Kind::Token(token.to_owned()), from)));
        }
        if settings.get("AZURE_TENANT_ID").is_none() {
            return Ok(None);
        }
        if let Some(secret) = settings.get("AZURE_CLIENT_SECRET") {
            let fields = &[("client_secret", secret)];
            return self
                .ask_authority(fields, "the secret in AZURE_CLIENT_SECRET")
                .map(Some);
        }
        if let Some(file) = settings.get("AZURE_FEDERATED_TOKEN_FILE") {
            let token = read_file(file)?;
            let kind = "urn:ietf:params:oauth:client-assertion-type:jwt-bearer";
            let fields = &[
                ("client_assertion_type", kind),
                ("client_assertion", token.trim()),
            ];
            return self
                .ask_authority(fields, "the token in AZURE_FEDERATED_TOKEN_FILE")
                .map(Some);
        }
        Ok(None)
    }

    fn keys_of_computer(&self) -> Result<Option<Keys>> {
        if self.settings.is_on("AZURE_NO_SIGN_REQUEST") == Some(true) {
            return Ok(None);
        }
        let own = self.token_of_computer()?;
        Ok(own.or_else(|| self.token_of_program()))
    }

    fn advice(&self) -> &'static str {
        "`az login` can make some, or AZURE_STORAGE_KEY or AZURE_STORAGE_SAS_TOKEN set one."
    }
}

/// Sign a request with the secret of a storage account.
pub(super) fn sign(
    account: &str,
    secret: &[u8],
    method: &Method,
    url: &Url,
    headers: &mut HeaderMap,
) -> Result<()> {
    let time = HeaderValue::from_str(&Moment::now().in_words())?;
    headers.insert(HeaderName::from_static("x-ms-date"), time);
    let signature = text_to_sign(account, method, url, headers)?;
    let signature = BASE64_STANDARD.encode(hmac(secret, &signature).as_ref());
    let signature = secret_value(&format!("SharedKey {account}:{signature}"))?;
    headers.insert(AUTHORIZATION, signature);
    Ok(())
}

fn text_to_sign(account: &str, method: &Method, url: &Url, headers: &HeaderMap) -> Result<String> {
    let value = |name: HeaderName| headers.get(name).map_or(Ok(""), |value| value.to_str());
    let content_md5 = headers
        .get("content-md5")
        .map_or(Ok(""), |value| value.to_str())?;
    let content_length = match value(CONTENT_LENGTH)? {
        "0" => "",
        other => other,
    };
    let date = if headers.contains_key("x-ms-date") {
        ""
    } else {
        value(DATE)?
    };
    let mut text = format!(
        "{method}\n{}\n{}\n{content_length}\n{content_md5}\n{}\n{date}\n{}\n{}\n{}\n{}\n{}\n",
        value(CONTENT_ENCODING)?,
        value(CONTENT_LANGUAGE)?,
        value(CONTENT_TYPE)?,
        value(IF_MODIFIED_SINCE)?,
        value(IF_MATCH)?,
        value(IF_NONE_MATCH)?,
        value(IF_UNMODIFIED_SINCE)?,
        value(RANGE)?,
    );
    let own = headers
        .iter()
        .filter(|(name, _)| name.as_str().starts_with("x-ms-"));
    let mut own: Vec<(&str, &str)> = own
        .map(|(name, value)| Ok((name.as_str(), value.to_str()?.trim())))
        .collect::<Result<Vec<_>>>()?;
    own.sort_unstable();
    text.extend(
        own.into_iter()
            .map(|(name, value)| format!("{name}:{value}\n")),
    );
    text += &format!("/{account}{}", url.path());
    let mut query: Vec<(String, String)> = Vec::new();
    for part in url.query().unwrap_or_default().split('&') {
        let (name, value) = part.split_once('=').unwrap_or((part, ""));
        let plain = |text| percent_decode_str(text).decode_utf8_lossy();
        query.push((plain(name).to_lowercase(), plain(value).into_owned()));
    }
    query.sort_unstable();
    let query = query.iter().filter(|(name, _)| !name.is_empty());
    text.extend(query.map(|(name, value)| format!("\n{name}:{value}")));
    Ok(text)
}

#[cfg(test)]
mod tests;
