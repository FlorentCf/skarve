use super::*;
use reqwest::header::ACCEPT;

#[test]
fn what_is_signed() {
    let url = "https://a.blob.core.windows.net/files/a%20b?restype=container&comp=list&prefix=x%2Fy&Marker=";
    let mut headers = HeaderMap::new();
    for (name, value) in [
        (RANGE, "bytes=0-9"),
        (IF_MATCH, "\"0x8\""),
        (ACCEPT, "*/*"),
        (HeaderName::from_static("x-ms-version"), "2021-12-02"),
        (
            HeaderName::from_static("x-ms-date"),
            "Fri, 24 May 2013 00:00:00 GMT",
        ),
    ] {
        headers.insert(name, HeaderValue::from_static(value));
    }
    let text = text_to_sign("a", &Method::GET, &Url::parse(url).unwrap(), &headers).unwrap();
    let expected = [
        "GET",
        "",
        "",
        "",
        "",
        "",
        "",
        "",
        "\"0x8\"",
        "",
        "",
        "bytes=0-9",
        "x-ms-date:Fri, 24 May 2013 00:00:00 GMT",
        "x-ms-version:2021-12-02",
        "/a/files/a%20b",
        "comp:list",
        "marker:",
        "prefix:x/y",
        "restype:container",
    ];
    assert_eq!(text, expected.join("\n"));
}

#[test]
fn keys_are_only_for_their_account() {
    let of = |values: &[(&'static str, &str)], account: &str| {
        let keys = Azure::new(Settings::of(values)).keys(account).unwrap();
        keys.map(|keys| match keys.kind {
            Kind::Account { name, secret } => {
                format!("{name} {}", String::from_utf8_lossy(&secret))
            }
            Kind::Query(query) => query,
            Kind::Token(token) => token,
            Kind::Pair { .. } => unreachable!("only Amazon and Google have these"),
        })
    };
    let mine = [
        ("AZURE_STORAGE_ACCOUNT", "me"),
        ("AZURE_STORAGE_KEY", "bXkga2V5"),
        (
            "AZURE_STORAGE_CONNECTION_STRING",
            "AccountName=other;SharedAccessSignature=?sig=1%3D",
        ),
    ];
    for (account, expected) in [
        ("me", Some("me my key")),
        ("me.blob.core.chinacloudapi.cn", Some("me my key")),
        ("other", Some("sig=1%3D")),
        ("third", None),
    ] {
        assert_eq!(of(&mine, account).as_deref(), expected, "{account}");
    }
    let everywhere = [("AZURE_STORAGE_ACCESS_TOKEN", "all")];
    assert_eq!(of(&everywhere, "me").as_deref(), Some("all"));
    let nowhere = [
        ("AZURE_STORAGE_ACCESS_TOKEN", "all"),
        ("AZURE_NO_SIGN_REQUEST", "YES"),
    ];
    assert_eq!(of(&nowhere, "me"), None);
}
