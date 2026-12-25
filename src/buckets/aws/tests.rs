use super::*;

const CONFIG: &str = r#"
# My settings
[default]
region = eu-west-1
aws_session_token = old

[profile some  one] ; a name with a space
region=us-west-2  # over there
services = mine
s3 =
    addressing_style = path
  max_concurrent_requests = 20
endpoint_url = https://all.example.org

[services mine]
sts =
  endpoint_url = https://sts.example.org
s3 =
  endpoint_url = https://s3.example.org
[other]
region = x
"#;
const CREDENTIALS: &str = "[default]\r\naws_access_key_id = A\r\nAWS_SECRET_ACCESS_KEY = b=#;/+\r\n[some one]\r\naws_session_token = c\r\n";

#[test]
fn files_with_settings() {
    let sections = Sections::read(CONFIG, CREDENTIALS);
    for (section, name, expected) in [
        ("profile default", "region", Some("eu-west-1")),
        ("profile default", "aws_access_key_id", Some("A")),
        ("profile default", "aws_secret_access_key", Some("b=#;/+")),
        // It belongs to other keys.
        ("profile default", "aws_session_token", None),
        ("profile some one", "region", Some("us-west-2")),
        ("profile some one", "s3.addressing_style", Some("path")),
        ("profile some one", "s3.max_concurrent_requests", Some("20")),
        (
            "profile some one",
            "endpoint_url",
            Some("https://all.example.org"),
        ),
        ("profile some one", "aws_session_token", Some("c")),
        (
            "services mine",
            "s3.endpoint_url",
            Some("https://s3.example.org"),
        ),
        ("services mine", "endpoint_url", None),
        ("profile other", "region", None),
    ] {
        assert_eq!(sections.get(section, name), expected, "{section} {name}");
    }
}

fn amazon(values: &[(&'static str, &str)]) -> Amazon {
    Amazon {
        settings: Settings::of(values),
        sections: Sections::read(CONFIG, CREDENTIALS),
    }
}

#[test]
fn profiles() {
    assert_eq!(amazon(&[]).region(), "eu-west-1");
    assert_eq!(amazon(&[]).elsewhere("b").unwrap(), None);
    let other = amazon(&[("AWS_PROFILE", "some one")]);
    assert_eq!(other.region(), "us-west-2");
    let server = other.elsewhere("b").unwrap();
    assert_eq!(server.as_deref(), Some("https://s3.example.org/b"));
    let other = amazon(&[("AWS_PROFILE", "some one"), ("AWS_REGION", "a-1")]);
    assert_eq!(other.region(), "a-1");
}

#[test]
fn servers_for_services() {
    let all = ["s3", "sts", "sso"];
    let of = |values: &[(&'static str, &str)]| {
        let amazon = amazon(values);
        all.map(|service| amazon.endpoint(service).unwrap_or("-").to_owned())
    };
    let ones = [
        "https://s3.example.org",
        "https://sts.example.org",
        "https://all.example.org",
    ];
    let profile = ("AWS_PROFILE", "some one");
    assert_eq!(of(&[]), ["-"; 3]);
    assert_eq!(of(&[profile]), ones);
    assert_eq!(
        of(&[profile, ("AWS_ENDPOINT_URL_STS", "a")]),
        [ones[0], "a", ones[2]]
    );
    assert_eq!(
        of(&[
            profile,
            ("AWS_ENDPOINT_URL_STS", "a"),
            ("AWS_ENDPOINT_URL", "b")
        ]),
        ["b", "a", "b"]
    );
    assert_eq!(
        of(&[profile, ("AWS_IGNORE_CONFIGURED_ENDPOINT_URLS", "true")]),
        ["-"; 3]
    );
}

#[test]
fn styles_of_addresses() {
    let style = |config: &str, server: &str, bucket: &str| {
        let amazon = Amazon {
            settings: Settings::of(&[("AWS_ENDPOINT_URL", server)]),
            sections: Sections::read(config, ""),
        };
        amazon.elsewhere(bucket).unwrap().unwrap()
    };
    // The programs of Amazon give the same.
    let ways = ["", "[default]\ns3 =\n  addressing_style = "];
    for (way, server, bucket, expected) in [
        ("", "https://a.com", "b", "https://a.com/b"),
        ("auto", "https://a.com", "b", "https://a.com/b"),
        ("path", "https://a.com", "b", "https://a.com/b"),
        ("virtual", "https://a.com", "b", "https://b.a.com"),
        ("virtual", "https://a.com", "b.c", "https://a.com/b.c"),
        (
            "virtual",
            "http://10.0.0.1:9000",
            "b",
            "http://10.0.0.1:9000/b",
        ),
    ] {
        let config = format!("{}{way}", ways[usize::from(!way.is_empty())]);
        assert_eq!(style(&config, server, bucket), expected, "{way}");
    }
}

#[test]
fn containers_give_keys_only_to_themselves() {
    for (address, is_refused) in [
        ("http://example.org/keys", true),
        ("http://127.0.0.1.example.org/keys", true),
        ("http://169.254.169.254/keys", true),
        // Nobody is there, but it was tried.
        ("http://127.0.0.1:9/keys", false),
        ("http://[::1]:9/keys", false),
    ] {
        let amazon = amazon(&[("AWS_CONTAINER_CREDENTIALS_FULL_URI", address)]);
        let error = amazon.from_container().err().unwrap().to_string();
        assert_eq!(
            error.contains("without encryption"),
            is_refused,
            "{address}: {error}"
        );
    }
}
