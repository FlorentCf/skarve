"""A server that plays Amazon, Google and Azure for tests: their buckets, and what hands out keys for them.

It checks signatures with its own code, by the rules that these companies have published.
"""

import base64
import hashlib
import hmac
import json
import threading
import time
from email.utils import parsedate_to_datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qsl, quote, unquote, urlsplit
from xml.sax.saxutils import escape

ACCOUNT = "someaccount"
ACCOUNT_KEY = base64.b64encode(b"the key of a storage account").decode()


def iso(seconds):
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(seconds))


def digest(key, text):
    return hmac.new(key, text.encode(), hashlib.sha256).digest()


class No(Exception):
    """What a server answers if it does not send a file."""

    def __init__(self, status, code, message="", region="", headers=()):
        self.status, self.headers = status, dict(headers)
        region = f"<Region>{region}</Region>" if region else ""
        text = f"<Error><Code>{code}</Code><Message>{escape(message)}</Message>{region}</Error>"
        self.body = f'<?xml version="1.0" encoding="UTF-8"?>\n{text}'.encode()


class Clouds:
    """`files` has the content of files by bucket and name. Everybody may read those in the bucket "open",
    but not with keys that nobody knows. For the others, a request needs a signature or a token.
    """

    def __init__(self):
        # Requests are what to do, name, query, and headers, whose names have small letters.
        self.files, self.requests = {}, []
        # Where buckets are that are not in "home-1".
        self.regions = {}
        # Keys of Amazon and Google by their id, with the secret and the token that belongs to them.
        self.keys = {"OWN": ("own/secret+", None)}
        # Tokens of Google and Azure.
        self.tokens = set()
        # What the server wants to see before it hands out keys.
        self.passwords = set()
        # Where the file is that was at /moved.
        self.moved = None
        # For how long keys work, and how many names of files an answer has.
        self.lifetime, self.page = 3600, 1000
        self.lock = threading.Lock()

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"
            disable_nagle_algorithm = True

            def do_GET(self):
                body = self.rfile.read(int(self.headers.get("Content-Length") or 0)).decode()
                address = urlsplit(self.path)
                self.name, self.query = address.path, dict(parse_qsl(address.query, keep_blank_values=True))
                headers = {name.lower(): value for name, value in self.headers.items()}
                with clouds.lock:
                    clouds.requests.append((self.command, unquote(self.name), self.query, headers))
                    try:
                        status, headers, content = clouds.answer(self, body)
                    except No as no:
                        status, headers, content = no.status, no.headers, no.body
                self.send_response(status)
                for name, value in {"Content-Length": len(content), **headers}.items():
                    self.send_header(name, str(value))
                self.end_headers()
                if self.command != "HEAD":
                    self.wfile.write(content)

            do_HEAD = do_PUT = do_POST = do_GET

            def log_message(self, *_):
                pass

        class HTTPServer(ThreadingHTTPServer):
            request_queue_size = 128
            daemon_threads = True

        clouds, self.http = self, HTTPServer(("127.0.0.1", 0), Handler)
        self.http.handle_error = lambda *_: None  # of clients that leave
        self.host = f"127.0.0.1:{self.http.server_port}"
        self.url = f"http://{self.host}"

    def __enter__(self):
        threading.Thread(target=self.http.serve_forever, args=(0.01,), daemon=True).start()
        return self

    def __exit__(self, *_):
        self.http.shutdown()
        self.http.server_close()

    def asked(self, start):
        """The requests for addresses that begin with something."""
        return [request for request in self.requests if request[1].startswith(start)]

    def answer(self, request, body):
        first = request.name.split("/")[1]
        plays = {
            "s3": self.amazon,
            "gs": self.google,
            "az": self.azure,
            "sts": self.role,
            "sso": self.login,
            "container": self.container,
            "latest": self.machine,
            "token": self.google_token,
            "computeMetadata": self.google_machine,
            "login": self.microsoft_token,
            "identity": self.azure_program,
            "metadata": self.azure_machine,
            "moved": lambda *_: (302, {"Location": self.moved}, b""),
        }
        if first not in plays:
            raise No(404, "NotFound")
        return plays[first](request, body)

    # Buckets

    def amazon(self, request, _):
        _, _, bucket, *name = request.name.split("/", 3)
        region = self.regions.get(bucket, "home-1")
        if "Authorization" in request.headers:
            self.check_amazon(request, region, "s3")
        elif bucket != "open":
            raise No(403, "AccessDenied", "Access Denied")
        return self.bucket(request, bucket, "".join(name), "NoSuchBucket", "NoSuchKey")

    def google(self, request, _):
        _, _, bucket, *name = request.name.split("/", 3)
        signature = request.headers.get("Authorization", "")
        if signature.startswith("AWS4"):
            self.check_amazon(request, "auto", "s3")
        elif signature:
            self.check_token(signature)
        elif bucket != "open":
            raise No(403, "AccessDenied", "Access denied.")
        return self.bucket(request, bucket, "".join(name), "NoSuchBucket", "NoSuchKey")

    def azure(self, request, _):
        _, _, account, container, *name = request.name.split("/", 4)
        signature = request.headers.get("Authorization", "")
        # Before this version, it does not know tokens.
        if request.headers["x-ms-version"] < "2017-11-09":
            raise No(400, "InvalidHeaderValue")
        if signature.startswith("SharedKey"):
            self.check_account(request, account)
        elif signature:
            self.check_token(signature)
        elif "sig" in request.query:
            if request.query["sig"] not in self.passwords:
                raise No(403, "AuthenticationFailed", "Signature did not match.\nRequestId:1\nTime:2")
        elif container != "open":
            # Strangers do not get to know what there is.
            raise No(404, "ResourceNotFound", "The specified resource does not exist.\nRequestId:1\nTime:2")
        return self.bucket(request, container, "".join(name), "ContainerNotFound", "BlobNotFound")

    def bucket(self, request, bucket, name, no_bucket, no_file):
        files = {name: content for (own, name), content in self.files.items() if own == bucket}
        if not files:
            raise No(404, no_bucket, "The specified bucket does not exist")
        if not name:
            return 200, {}, self.names(dict(sorted(files.items())), request.query).encode()
        name = unquote(name)
        if name not in files:
            raise No(404, no_file, "The specified key does not exist.")
        content = files[name]
        etag = f'"{hashlib.md5(content).hexdigest()}"'
        if request.headers.get("If-Match", etag) != etag:
            raise No(412, "PreconditionFailed")
        headers = {"ETag": etag, "Accept-Ranges": "bytes"}
        part = request.headers.get("Range")
        if not part:
            return 200, headers, content
        first, last = part.removeprefix("bytes=").split("-")
        first, last = (int(first), int(last)) if first else (len(content) - int(last), len(content))
        first, last = max(first, 0), min(last, len(content) - 1)
        headers["Content-Range"] = f"bytes {first}-{last}/{len(content)}"
        return 206, headers, content[first : last + 1]

    def names(self, files, query):
        """An answer about what is in a bucket."""
        start, is_azure = query.get("prefix", ""), query.get("comp") == "list"
        assert is_azure and query["restype"] == "container" or query["list-type"] == "2"
        found = {}
        for name in files:
            if name.startswith(start):
                folder, slash, _ = name[len(start) :].partition("/")
                is_folder = bool(slash) and query.get("delimiter") == "/"
                found[f"{start}{folder}/" if is_folder else name] = is_folder
        first = int(query.get("marker" if is_azure else "continuation-token", "0/").rstrip("/"))
        some = list(found.items())[first : first + self.page]
        # A sign that has to be written in another way in the next request.
        more = f"{first + self.page}/" if first + self.page < len(found) else ""
        if is_azure:
            length = "<Properties><Content-Length>{}</Content-Length></Properties>"
            kinds = f"<Blob><Name>{{}}</Name>{length}</Blob>", "<BlobPrefix><Name>{}</Name></BlobPrefix>"
            text = "<EnumerationResults><Blobs>{}</Blobs><NextMarker>{}</NextMarker></EnumerationResults>"
        else:
            kinds = "<Contents><Key>{}</Key><Size>{}</Size></Contents>", "<CommonPrefixes><Prefix>{}</Prefix></CommonPrefixes>"
            text = "<ListBucketResult>{}<NextContinuationToken>{}</NextContinuationToken></ListBucketResult>"
            text = text if more else text.replace("<NextContinuationToken>{}</NextContinuationToken>", "")
        some = (kinds[is_folder].format(escape(name), len(files.get(name, ""))) for name, is_folder in some)
        return text.format("".join(some), more)

    # Signatures and tokens

    def check_token(self, signature):
        if signature.removeprefix("Bearer ") not in self.tokens:
            raise No(401, "InvalidAuthenticationInfo", "Invalid Credentials")

    def check_amazon(self, request, region, service, body=""):
        kind, parts = request.headers["Authorization"].split(" ", 1)
        assert kind == "AWS4-HMAC-SHA256"
        parts = dict(part.strip().split("=", 1) for part in parts.split(","))
        id, day, own_region, own_service, end = parts["Credential"].split("/")
        if id not in self.keys:
            raise No(403, "InvalidAccessKeyId", "The AWS Access Key Id you provided does not exist in our records.")
        if own_region != region:
            message = f"The authorization header is malformed; the region '{own_region}' is wrong; expecting '{region}'"
            raise No(400, "AuthorizationHeaderMalformed", message, region)
        secret, token = self.keys[id]
        moment, content = request.headers["x-amz-date"], request.headers["x-amz-content-sha256"]
        if request.headers.get("x-amz-security-token") != token:
            raise No(400, "InvalidToken", "The provided token is malformed or otherwise invalid.")
        assert (own_service, end, day) == (service, "aws4_request", moment[:8])
        assert abs(time.time() - time.mktime(time.strptime(moment + "UTC", "%Y%m%dT%H%M%SZ%Z")) + time.timezone) < 900
        assert content == hashlib.sha256(body.encode()).hexdigest()
        names = parts["SignedHeaders"].split(";")
        own = [name.lower() for name in request.headers if name.lower().startswith(("x-amz-", "x-goog-"))]
        assert names == sorted({"host", *own})
        path = quote(unquote(request.name), safe="/~")
        query = "&".join(f"{quote(name, safe='~')}={quote(value, safe='~')}" for name, value in sorted(request.query.items()))
        lines = [request.command, path, query, *(f"{name}:{request.headers[name].strip()}" for name in names), ""]
        text = "\n".join([*lines, ";".join(names), content])
        text = "\n".join([kind, moment, f"{day}/{region}/{service}/{end}", hashlib.sha256(text.encode()).hexdigest()])
        key = f"AWS4{secret}".encode()
        for part in (day, region, service, end):
            key = digest(key, part)
        if digest(key, text).hex() != parts["Signature"]:
            raise No(403, "SignatureDoesNotMatch", "The request signature we calculated does not match")

    def check_account(self, request, account):
        given = request.headers["Authorization"]
        assert abs(time.time() - parsedate_to_datetime(request.headers["x-ms-date"]).timestamp()) < 900
        standard = ["Content-Encoding", "Content-Language", "Content-Length", "Content-MD5", "Content-Type", "Date"]
        standard += ["If-Modified-Since", "If-Match", "If-None-Match", "If-Unmodified-Since", "Range"]
        values = [request.headers.get(name, "") for name in standard]
        own = sorted((name.lower(), value) for name, value in request.headers.items() if name.lower().startswith("x-ms-"))
        query = [f"{name.lower()}:{value}" for name, value in sorted(request.query.items())]
        lines = [request.command, *values, *(f"{name}:{value.strip()}" for name, value in own)]
        text = "\n".join([*lines, "\n".join([f"/{account}{request.name}", *query])])
        signature = base64.b64encode(digest(base64.b64decode(ACCOUNT_KEY), text)).decode()
        if given != f"SharedKey {account}:{signature}":
            raise No(403, "AuthenticationFailed", "Server failed to authenticate the request.\nRequestId:1\nTime:2")

    # What hands out keys

    def check_password(self, password):
        if password not in self.passwords:
            raise No(401, "AccessDenied", "This is not the right password")

    def new_keys(self):
        """New keys for Amazon, and when they end."""
        number = len(self.keys)
        self.keys[f"NEW{number}"] = f"new/secret{number}", f"token+/{number}=="
        return f"NEW{number}", *self.keys[f"NEW{number}"], time.time() + self.lifetime

    def new_pair(self):
        """The same as JSON."""
        id, secret, token, end = self.new_keys()
        return json.dumps({"Version": 1, "AccessKeyId": id, "SecretAccessKey": secret, "Token": token, "Expiration": iso(end)})

    def new_token(self, **more):
        token = f"token.{len(self.tokens)}"
        self.tokens.add(token)
        return 200, {}, json.dumps({"access_token": token, "expires_in": self.lifetime, **more}).encode()

    def role(self, request, body):
        assert request.command == "POST" and not request.query
        form = dict(parse_qsl(body))
        action = form["Action"]
        if action == "AssumeRole":
            self.check_amazon(request, "home-1", "sts", body)
            assert form.get("ExternalId") in (None, "some id")
        else:
            assert action == "AssumeRoleWithWebIdentity"
            self.check_password(form["WebIdentityToken"])
        assert form["Version"] == "2011-06-15" and form["RoleSessionName"]
        if not form["RoleArn"].endswith(":role/reader"):
            body = "<ErrorResponse><Error><Code>AccessDenied</Code><Message>not for you</Message></Error></ErrorResponse>"
            return 403, {}, body.encode()
        id, secret, token, end = self.new_keys()
        body = f"""<{action}Response xmlns="https://sts.amazonaws.com/doc/2011-06-15/"><{action}Result><Credentials>
            <AccessKeyId>{id}</AccessKeyId><SecretAccessKey>{secret}</SecretAccessKey><SessionToken>{token}</SessionToken>
            <Expiration>{iso(end)}</Expiration></Credentials></{action}Result></{action}Response>"""
        return 200, {}, body.encode()

    def login(self, request, _):
        assert request.name == "/sso/federation/credentials"
        assert request.query == {"role_name": "a reader", "account_id": "123"}
        self.check_password(request.headers["x-amz-sso_bearer_token"])
        id, secret, token, end = self.new_keys()
        keys = {"accessKeyId": id, "secretAccessKey": secret, "sessionToken": token, "expiration": int(1000 * end)}
        return 200, {}, json.dumps({"roleCredentials": keys}).encode()

    def container(self, request, _):
        self.check_password(request.headers["Authorization"])
        return 200, {}, self.new_pair().encode()

    def machine(self, request, _):
        if request.name == "/latest/api/token":
            assert request.command == "PUT" and int(request.headers["x-aws-ec2-metadata-token-ttl-seconds"]) > 0
            return 200, {}, b"a machine"
        assert request.headers["x-aws-ec2-metadata-token"] == "a machine"
        name = request.name.removeprefix("/latest/meta-data/iam/security-credentials/")
        assert name in ("", "reader")
        return 200, {}, self.new_pair().encode() if name else b"reader"

    def google_token(self, request, body):
        assert request.command == "POST" and not request.query
        form = dict(parse_qsl(body))
        if form["grant_type"] == "refresh_token":
            self.check_password(form["refresh_token"])
            assert (form["client_id"], form["client_secret"]) == ("a program", "its secret")
        else:
            assert form["grant_type"] == "urn:ietf:params:oauth:grant-type:jwt-bearer"
            self.tickets = [*getattr(self, "tickets", []), form["assertion"]]
        return self.new_token()

    def google_machine(self, request, _):
        assert request.name.endswith("/instance/service-accounts/default/token")
        assert request.headers["Metadata-Flavor"] == "Google"
        return self.new_token()

    def microsoft_token(self, request, body):
        assert request.command == "POST" and request.name == "/login/a-tenant/oauth2/v2.0/token"
        form = dict(parse_qsl(body))
        assert (form["grant_type"], form["client_id"]) == ("client_credentials", "a-client")
        assert form["scope"] == "https://storage.azure.com/.default"
        password = form.get("client_secret") or form["client_assertion"]
        if password not in self.passwords:
            answer = {"error": "invalid_client", "error_description": "AADSTS7000215: Invalid client secret.\r\nTrace ID: 1"}
            return 401, {}, json.dumps(answer).encode()
        return self.new_token()

    def azure_program(self, request, _):
        assert request.query["resource"] == "https://storage.azure.com/"
        self.check_password(request.headers["X-IDENTITY-HEADER"])
        # This server writes numbers as text.
        return self.new_token(expires_in=str(self.lifetime))

    def azure_machine(self, request, _):
        assert request.name == "/metadata/identity/oauth2/token" and request.headers["Metadata"] == "true"
        assert request.query["resource"] == "https://storage.azure.com/"
        return self.new_token(expires_in=str(self.lifetime))
