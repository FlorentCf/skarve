"""Rasters and zones in buckets, with and without keys, and all the ways to get some."""

import base64
import datetime
import hashlib
import json
import os
import shlex
import shutil
import subprocess
import sys

import geopandas
import numpy as np
import pandas as pd
import pytest
import rasterio
from affine import Affine
from rasterio.session import AzureSession
from shapely.geometry import box

from clouds import ACCOUNT, ACCOUNT_KEY, Clouds, iso
from skarve import EngineError, Skarve, mosaic, zonal_stats

CRS = "EPSG:32631"
SIZE = 512
STATS = ["count", "mean", "median"]
ZONES = [box(500_100 + 900 * x, 5_995_000 + 900 * y, 500_800 + 900 * x, 5_995_800 + 900 * y) for x in range(5) for y in range(5)]
OPENSSL = shutil.which("openssl")
AZURE = f"az://closed@{ACCOUNT}.blob.core.windows.net"


@pytest.fixture(scope="module")
def raster(tmp_path_factory):
    path = tmp_path_factory.mktemp("buckets") / "dem.tif"
    options = {"driver": "GTiff", "dtype": "float32", "crs": CRS, "transform": Affine(10, 0, 500_000, 0, -10, 6_000_000)}
    tiles = {"tiled": True, "blockxsize": 128, "blockysize": 128, "compress": "deflate"}
    with rasterio.open(path, "w", width=SIZE, height=SIZE, count=1, **options, **tiles) as dataset:
        dataset.write(np.random.default_rng(1).normal(500, 100, (SIZE, SIZE)).astype("f4"), 1)
    return path


@pytest.fixture(scope="module")
def expected(raster):
    return zonal_stats(ZONES, str(raster), STATS)


@pytest.fixture
def home(monkeypatch, tmp_path):
    """The home folder of a user without any keys, on a computer that does not get some either."""
    for name in list(os.environ):
        if name.startswith(("AWS_", "AZURE_", "GOOGLE_", "GCE_", "GS_", "CLOUDSDK_", "IDENTITY_", "STORAGE_")):
            monkeypatch.delenv(name)
    home, programs = tmp_path / "home", tmp_path / "programs"
    home.mkdir()
    programs.mkdir()
    for name, value in {
        "HOME": home,
        "USERPROFILE": home,
        "APPDATA": home,
        # Whoever runs the tests may be logged in.
        "PATH": programs,
        "AWS_EC2_METADATA_DISABLED": "true",
        "NO_GCE_CHECK": "true",
        "AZURE_POD_IDENTITY_AUTHORITY_HOST": "http://127.0.0.1:9",
    }.items():
        monkeypatch.setenv(name, str(value))
    return home


@pytest.fixture
def clouds(raster, home, monkeypatch):
    with Clouds() as clouds:
        for name, value in {
            "AWS_ENDPOINT_URL_S3": f"{clouds.url}/s3",
            "AWS_ENDPOINT_URL_STS": f"{clouds.url}/sts",
            "AWS_ENDPOINT_URL_SSO": f"{clouds.url}/sso",
            "AWS_REGION": "home-1",
            "STORAGE_EMULATOR_HOST": f"{clouds.url}/gs",
            "AZURE_STORAGE_CONNECTION_STRING": f"AccountName={ACCOUNT};BlobEndpoint={clouds.url}/az/{ACCOUNT};",
        }.items():
            monkeypatch.setenv(name, value)
        content = raster.read_bytes()
        clouds.files = {(bucket, "dem.tif"): content for bucket in ("open", "closed")}
        yield clouds


def program(home, name, code):
    """A program that somebody has installed."""
    script = home / f"{name}.py"
    script.write_text(code)
    if os.name == "nt":
        path = home.parent / "programs" / f"{name}.cmd"
        path.write_text(f'@"{sys.executable}" "{script}" %*\n')
    else:
        path = home.parent / "programs" / name
        path.write_text(f'#!/bin/sh\nexec {shlex.quote(sys.executable)} {shlex.quote(str(script))} "$@"\n')
        path.chmod(0o755)


def check(clouds, address, expected):
    found = zonal_stats(ZONES, address, STATS)
    pd.testing.assert_frame_equal(found, expected, check_exact=True)


@pytest.mark.parametrize("address", ["s3://open/dem.tif", "gs://open/dem.tif", AZURE.replace("closed", "open") + "/dem.tif"])
def test_public_buckets_need_no_keys(address, clouds, expected):
    check(clouds, address, expected)
    assert not any("authorization" in headers for *_, headers in clouds.requests)
    assert {name.rsplit("/", 1)[1] for _, name, *_ in clouds.requests} == {"dem.tif"}


def test_public_buckets_with_keys_that_are_not_for_them(clouds, expected, monkeypatch):
    monkeypatch.setenv("AWS_ACCESS_KEY_ID", "UNKNOWN")
    monkeypatch.setenv("AWS_SECRET_ACCESS_KEY", "secret")
    for _ in range(2):
        check(clouds, "s3://open/dem.tif", expected)
    # Nobody forgets that at once.
    assert ["authorization" in headers for *_, headers in clouds.requests].count(True) == 1


def in_environment(clouds, home, set):
    clouds.keys["LENT"] = "lent/secret", "lent+token=="
    set("AWS_ACCESS_KEY_ID", "LENT")
    set("AWS_SECRET_ACCESS_KEY", "lent/secret")
    set("AWS_SESSION_TOKEN", "lent+token==")


def write(home, config="", credentials=""):
    (home / ".aws").mkdir()
    (home / ".aws/config").write_text(config)
    (home / ".aws/credentials").write_text(credentials)


def in_credentials(clouds, home, set):
    write(home, credentials="# A note\n[default]\naws_access_key_id = OWN ; mine\naws_secret_access_key=own/secret+\n")


def in_a_profile(clouds, home, set):
    # The token in the first file belongs to other keys.
    config = "[default]\nregion=x-1\n[profile some one]\nregion = home-1\naws_session_token = old\n"
    write(home, config, "[some one]\naws_access_key_id = OWN\naws_secret_access_key = own/secret+\n")
    set("AWS_PROFILE", "some one")
    os.environ.pop("AWS_REGION")


def with_a_role(clouds, home, set):
    config = "[profile a]\nrole_arn = arn:aws:iam::1:role/reader\nsource_profile = b\nexternal_id = some id\n"
    write(home, config, "[b]\naws_access_key_id = OWN\naws_secret_access_key = own/secret+\n")
    set("AWS_PROFILE", "a")


def with_a_role_of_its_own_keys(clouds, home, set):
    config = "[default]\nrole_arn = arn:aws:iam::1:role/reader\nsource_profile = default\n"
    write(home, config, "[default]\naws_access_key_id = OWN\naws_secret_access_key = own/secret+\n")


def with_a_role_by_other_keys(clouds, home, set):
    write(home, "[default]\nrole_arn = arn:aws:iam::1:role/reader\ncredential_source = EcsContainer\n")
    in_a_container(clouds, home, set)


def of_kubernetes(clouds, home, set):
    (home / "token").write_text("a pod\n")
    clouds.passwords = {"a pod"}
    set("AWS_ROLE_ARN", "arn:aws:iam::1:role/reader")
    set("AWS_WEB_IDENTITY_TOKEN_FILE", str(home / "token"))


def after_a_login(clouds, home, set):
    start = "sso_region = home-1\nsso_registration_scopes = sso:account:access\n"
    config = "[default]\nsso_session = my-login\nsso_account_id = 123\nsso_role_name = a reader\n"
    write(home, f"{config}[sso-session my-login]\nsso_start_url = https://my.example/start\n{start}")
    log_in(clouds, home, "my-login")


def log_in(clouds, home, name, seconds=3600):
    folder = home / ".aws/sso/cache"
    folder.mkdir(parents=True)
    login = {"accessToken": "logged in", "expiresAt": iso(datetime.datetime.now().timestamp() + seconds)}
    (folder / f"{hashlib.sha1(name.encode()).hexdigest()}.json").write_text(json.dumps(login))
    clouds.passwords = {"logged in"}


def after_an_older_login(clouds, home, set):
    start = "sso_start_url = https://my.example/start\nsso_region = home-1\n"
    write(home, f"[default]\n{start}sso_account_id = 123\nsso_role_name = a reader\n")
    log_in(clouds, home, "https://my.example/start")


def by_a_program(clouds, home, set):
    script = home / "my keys.py"
    script.write_text(f"import sys\nassert sys.argv[1:] == ['a b', '']\nprint({clouds.new_pair()!r})")
    write(home, f'[default]\ncredential_process = "{sys.executable}" "{script}" "a b" ""\n')


def in_a_container(clouds, home, set):
    clouds.passwords = {"a container"}
    (home / "password").write_text("a container")
    set("AWS_CONTAINER_CREDENTIALS_FULL_URI", f"{clouds.url}/container/keys")
    set("AWS_CONTAINER_AUTHORIZATION_TOKEN_FILE", str(home / "password"))


def of_a_machine(clouds, home, set):
    set("AWS_EC2_METADATA_DISABLED", "false")
    set("AWS_EC2_METADATA_SERVICE_ENDPOINT", clouds.url)


def as_text_in_environment(clouds, home, set):
    set("GS_ACCESS_KEY_ID", "OWN")
    set("GS_SECRET_ACCESS_KEY", "own/secret+")


def as_token_in_environment(clouds, home, set):
    clouds.tokens = {"mine"}
    set("GOOGLE_OAUTH_ACCESS_TOKEN", "mine")
    set("AZURE_STORAGE_ACCESS_TOKEN", "mine")


def of_a_person(clouds, home, set):
    clouds.passwords = {"a login"}
    folder = home / ("gcloud" if os.name == "nt" else ".config/gcloud")
    folder.mkdir(parents=True)
    login = {"type": "authorized_user", "client_id": "a program", "client_secret": "its secret", "refresh_token": "a login"}
    login["token_uri"] = f"{clouds.url}/token"
    (folder / "application_default_credentials.json").write_text(json.dumps(login))


def by_gcloud(clouds, home, set):
    of_a_person(clouds, home, set)
    clouds.tokens = {"another"}
    (home / "other.json").write_text(json.dumps({"type": "external_account"}))
    set("GOOGLE_APPLICATION_CREDENTIALS", str(home / "other.json"))
    program(home, "gcloud", "import sys\nassert 'print-access-token' in sys.argv\nprint('another')")


def of_a_machine_of_google(clouds, home, set):
    set("NO_GCE_CHECK", "false")
    set("GCE_METADATA_HOST", clouds.host)


def of_an_account(clouds, home, set):
    set("AZURE_STORAGE_ACCOUNT", ACCOUNT)
    set("AZURE_STORAGE_KEY", ACCOUNT_KEY)


def in_a_connection_string(clouds, home, set):
    set("AZURE_STORAGE_CONNECTION_STRING", f"{os.environ['AZURE_STORAGE_CONNECTION_STRING']}AccountKey={ACCOUNT_KEY}")


def as_a_part_of_the_address(clouds, home, set):
    clouds.passwords = {"a+b/c="}
    set("AZURE_STORAGE_ACCOUNT", ACCOUNT)
    set("AZURE_STORAGE_SAS_TOKEN", "?sv=2022-11-02&sig=a%2Bb%2Fc%3D")


def by_microsoft(clouds, home, set):
    clouds.passwords = {"a program"}
    set("AZURE_AUTHORITY_HOST", f"{clouds.url}/login")
    set("AZURE_TENANT_ID", "a-tenant")
    set("AZURE_CLIENT_ID", "a-client")
    set("AZURE_CLIENT_SECRET", "a program")


def by_microsoft_for_kubernetes(clouds, home, set):
    by_microsoft(clouds, home, set)
    set("AZURE_CLIENT_SECRET", "")
    (home / "token").write_text("a program")
    set("AZURE_FEDERATED_TOKEN_FILE", str(home / "token"))


def of_a_program_at_azure(clouds, home, set):
    clouds.passwords = {"a function"}
    set("IDENTITY_ENDPOINT", f"{clouds.url}/identity")
    set("IDENTITY_HEADER", "a function")


def of_a_machine_of_azure(clouds, home, set):
    set("AZURE_POD_IDENTITY_AUTHORITY_HOST", clouds.url)


def by_az(clouds, home, set):
    clouds.tokens = {"my login"}
    answer = json.dumps({"accessToken": "my login", "expiresOn": "2026-01-01 00:00:00.000000"})
    program(home, "az", f"import sys\nassert 'https://storage.azure.com/' in sys.argv\nprint({answer!r})")


WAYS = {
    "s3://closed": [
        in_environment, in_credentials, in_a_profile, with_a_role, with_a_role_of_its_own_keys, with_a_role_by_other_keys,
        of_kubernetes, after_a_login, after_an_older_login, by_a_program, in_a_container, of_a_machine,
    ],
    "gs://closed": [as_text_in_environment, as_token_in_environment, of_a_person, by_gcloud, of_a_machine_of_google],
    AZURE: [
        of_an_account, in_a_connection_string, as_a_part_of_the_address, as_token_in_environment, by_microsoft,
        by_microsoft_for_kubernetes, of_a_program_at_azure, of_a_machine_of_azure, by_az,
    ],
}  # fmt: skip


@pytest.mark.parametrize("bucket, way", [(bucket, way) for bucket, ways in WAYS.items() for way in ways])
def test_keys(bucket, way, clouds, home, expected, monkeypatch):
    way(clouds, home, monkeypatch.setenv)
    before = len(clouds.keys) + len(clouds.tokens)
    for _ in range(2):
        check(clouds, f"{bucket}/dem.tif", expected)
    # They work for a while, so nobody asks for some twice. A role needs two pairs in one case.
    assert len(clouds.keys) + len(clouds.tokens) - before <= (2 if way is with_a_role_by_other_keys else 1)
    # Only the first request can be one too many.
    asked = [("authorization" in headers or "sig" in query) for _, name, query, headers in clouds.requests if "dem.tif" in name]
    assert asked.count(False) <= 1 and len(asked) > 5


def lend(clouds, monkeypatch, secret="lent/secret"):
    in_environment(clouds, None, monkeypatch.setenv)
    monkeypatch.setenv("AWS_SECRET_ACCESS_KEY", secret)


def test_a_role_that_nobody_may_take(clouds, home):
    config = "[default]\nrole_arn = arn:aws:iam::1:role/writer\nsource_profile = default\n"
    write(home, config, "[default]\naws_access_key_id = OWN\naws_secret_access_key = own/secret+\n")
    with pytest.raises(EngineError, match="There are no keys to ask with: the profile default of AWS: .*not for you"):
        zonal_stats(ZONES, "s3://closed/dem.tif", STATS)


def test_a_login_that_is_over(clouds, home, expected, monkeypatch):
    after_a_login(clouds, home, monkeypatch.setenv)
    shutil.rmtree(home / ".aws/sso")
    log_in(clouds, home, "my-login", seconds=-5)
    with pytest.raises(EngineError, match="the login is over; log in with `aws sso login --profile default`"):
        zonal_stats(ZONES, "s3://closed/dem.tif", STATS)
    if os.name != "nt":
        # That program can make it longer.
        program(home, "aws", f"import sys\nassert sys.argv[-2:] == ['--profile', 'default']\nprint({clouds.new_pair()!r})")
        monkeypatch.setenv("AWS_DEFAULT_REGION", "changed")
        check(clouds, "s3://closed/dem.tif", expected)


@pytest.mark.skipif(not OPENSSL, reason="needs openssl to make a key")
def test_a_program_that_signs_for_google(clouds, home, expected, monkeypatch, tmp_path):
    def openssl(*command):
        subprocess.run([OPENSSL, *command], cwd=tmp_path, check=True, capture_output=True)

    openssl("genpkey", "-algorithm", "RSA", "-pkeyopt", "rsa_keygen_bits:2048", "-out", "private.pem")
    openssl("pkey", "-in", "private.pem", "-pubout", "-out", "public.pem")
    user = {"type": "service_account", "client_email": "reader@example.org", "private_key_id": "7"}
    user |= {"private_key": (tmp_path / "private.pem").read_text(), "token_uri": f"{clouds.url}/token"}
    (home / "user.json").write_text(json.dumps(user))
    monkeypatch.setenv("GOOGLE_APPLICATION_CREDENTIALS", str(home / "user.json"))
    check(clouds, "gs://closed/dem.tif", expected)

    text, signature = clouds.tickets[0].rsplit(".", 1)
    plain = lambda part: base64.urlsafe_b64decode(part + "=" * (-len(part) % 4))
    head, body = (json.loads(plain(part)) for part in text.split("."))
    assert head == {"alg": "RS256", "typ": "JWT", "kid": "7"}
    assert (body["iss"], body["aud"], body["exp"] - body["iat"]) == ("reader@example.org", f"{clouds.url}/token", 3600)
    assert body["scope"] == "https://www.googleapis.com/auth/devstorage.read_only"
    (tmp_path / "text").write_text(text)
    (tmp_path / "signature").write_bytes(plain(signature))
    openssl("dgst", "-sha256", "-verify", "public.pem", "-signature", "signature", "text")


def test_a_bucket_in_another_region(clouds, expected, monkeypatch):
    lend(clouds, monkeypatch)
    clouds.regions["closed"] = "far-2"
    for _ in range(2):
        check(clouds, "s3://closed/dem.tif", expected)
    # The server has said once where it is.
    regions = [headers["authorization"].split("/")[2] for *_, headers in clouds.requests]
    assert regions.count("home-1") == 1 and set(regions) == {"home-1", "far-2"}


@pytest.mark.parametrize("bucket", WAYS)
def test_names_with_all_kinds_of_characters(bucket, clouds, expected, monkeypatch):
    lend(clouds, monkeypatch)
    in_a_connection_string(clouds, None, monkeypatch.setenv)
    monkeypatch.setenv("GS_ACCESS_KEY_ID", "OWN")
    monkeypatch.setenv("GS_SECRET_ACCESS_KEY", "own/secret+")
    name = "a b//ü+#1 x=%41&y=(1)'!,;:@$~_[2]\\{日本}.tif"
    clouds.files["closed", name] = clouds.files["closed", "dem.tif"]
    check(clouds, f"{bucket}/{name}", expected)


def no_keys(clouds, home, set):
    pass


def wrong_keys(clouds, home, set):
    in_environment(clouds, home, set)
    set("AWS_SECRET_ACCESS_KEY", "another/secret")
    set("GOOGLE_OAUTH_ACCESS_TOKEN", "nobody's")
    of_an_account(clouds, home, set)
    set("AZURE_STORAGE_KEY", base64.b64encode(b"another/secret").decode())


def a_profile_that_is_not_there(clouds, home, set):
    set("AWS_PROFILE", "me")


NO = "the server does not allow this, or it has no such file"


@pytest.mark.parametrize(
    "way, address, message",
    [
        (no_keys, "s3://closed/dem.tif", f"{NO} (HTTP 403 Forbidden): Access Denied. It was asked without keys. AWS_ACCESS_KEY_ID"),
        (no_keys, "gs://closed/dem.tif", f"{NO} (HTTP 403 Forbidden): Access denied. It was asked without keys. `gcloud auth"),
        (no_keys, f"{AZURE}/dem.tif", f"{NO} (HTTP 404 Not Found): The specified resource does not exist. It was asked without keys. `az login`"),
        (wrong_keys, "s3://closed/dem.tif", "we calculated does not match. It was asked with the keys in AWS_ACCESS_KEY_ID."),
        (wrong_keys, "gs://closed/dem.tif", "Invalid Credentials. It was asked with the token in GOOGLE_OAUTH_ACCESS_TOKEN."),
        (wrong_keys, f"{AZURE}/dem.tif", "to authenticate the request. It was asked with the key in AZURE_STORAGE_KEY."),
        (a_profile_that_is_not_there, "s3://closed/dem.tif", "There are no keys to ask with: the files of AWS have no profile me"),
        (no_keys, "s3://open/none.tif", "the server has no such file (HTTP 404"),
        (no_keys, "s3://nowhere/dem.tif", NO),
        (in_environment, "s3://nowhere/dem.tif", "there is no bucket nowhere"),
        (in_environment, "s3://closed/none.tif", "the server has no such file (HTTP 404"),
        (no_keys, "s3://open/a/../dem.tif", "cannot have a folder . or .."),
        (no_keys, "s3://op en/dem.tif", "is not the name of a bucket"),
        (no_keys, "s3:///dem.tif", "is not the name of a bucket"),
        (no_keys, "az://closed@example.org/dem.tif", "example.org is not a server of Azure"),
        (no_keys, "s3://open/*.png", "no file matches s3://open/*.png"),
        (no_keys, "s3://closed/*.tif", f"cannot see which files are in this bucket: {NO}"),
    ],
)  # fmt: skip
def test_messages(way, address, message, clouds, home, monkeypatch):
    way(clouds, home, monkeypatch.setenv)
    with pytest.raises(EngineError) as error:
        zonal_stats(ZONES, address, STATS)
    assert message in str(error.value)
    assert not any(secret in str(error.value) for secret in ("/secret", "nobody's", "lent+token"))


def test_an_account_that_nobody_names(home):
    with pytest.raises(EngineError, match="does not say the storage account: set AZURE_STORAGE_ACCOUNT"):
        zonal_stats(ZONES, "az://closed/dem.tif", STATS)


@pytest.mark.parametrize("bucket", WAYS)
def test_patterns(bucket, clouds, home, monkeypatch, raster, expected, tmp_path):
    lend(clouds, monkeypatch)
    in_a_connection_string(clouds, home, monkeypatch.setenv)
    as_text_in_environment(clouds, home, monkeypatch.setenv)
    clouds.page = 2
    with rasterio.open(raster) as whole:
        for row in range(2):
            for column in range(2):
                window = rasterio.windows.Window(256 * column, 256 * row, 256, 256)
                profile = whole.profile | {"width": 256, "height": 256, "transform": whole.window_transform(window)}
                with rasterio.open(tmp_path / "part.tif", "w", **profile) as part:
                    part.write(whole.read(window=window))
                content = (tmp_path / "part.tif").read_bytes()
                clouds.files["closed", f"tiles/y{row}/dem_{column}.tif"] = content
    # A folder is only a part of names. But some programs make an empty file for it.
    for name in ("tiles/", "tiles/y0/", "tiles/y1/", "only/", "only/y0/"):
        clouds.files["closed", name] = b""
    for column in range(2):
        for row in range(2):
            clouds.files["closed", f"only/y{row}/{column}"] = clouds.files["closed", f"tiles/y{row}/dem_{column}.tif"]
    others = "tiles/dem_9.tif", "tiles/y1/old/dem_0.tif"
    for name in (*others, "tiles/y0/notes.txt", "tiles/y0/.dem_3.tif", "tiles/y0/dem_33.tif", "tiles/.old/dem_0.tif"):
        clouds.files["closed", name] = b"This is not a raster."
    for pattern in ("tiles/y?/dem_?.tif", "*/y*/dem_?.tif", "only/y*/*"):
        check(clouds, f"{bucket}/{pattern}", expected)
    check(clouds, mosaic([f"{bucket}/tiles/y0/dem_?.tif", f"{bucket}/tiles/y1/dem_?.tif"]), expected)
    for name in others:
        del clouds.files["closed", name]
    for pattern in ("tiles/**/dem_?.tif", "**/y*/dem_?.tif"):
        check(clouds, f"{bucket}/{pattern}", expected)


def test_zones(clouds, home, raster, expected, monkeypatch, tmp_path):
    lend(clouds, monkeypatch)
    frame = geopandas.GeoDataFrame({"name": [f"zone {i}" for i in range(len(ZONES))]}, geometry=ZONES, crs=CRS)
    for name in ("zones.gpkg", "zones.geojson", "zones.fgb", "zones.shp"):
        frame.to_file(tmp_path / name, engine="pyogrio", **({"SPATIAL_INDEX": "NO"} if name.endswith("fgb") else {}))
    with open(tmp_path / "zones.parquet", "wb") as file:
        frame.to_parquet(file)
    shutil.make_archive(str(tmp_path / "packed"), "zip", tmp_path, "zones.shp")
    for path in tmp_path.glob("*.*"):
        if path.is_file():
            clouds.files["closed", f"my zones/{path.name}"] = path.read_bytes()
    for name in ("zones.gpkg", "zones.geojson", "zones.fgb", "zones.shp", "zones.parquet"):
        found = zonal_stats(f"s3://closed/my zones/{name}", "s3://closed/dem.tif", STATS, include=["name"])
        assert found.pop("name").tolist() == frame["name"].tolist()
        np.testing.assert_allclose(found, expected, rtol=1e-9)
    # What belongs to a shapefile has other names.
    assert {name.rsplit(".", 1)[1] for _, name, *_ in clouds.asked("/s3/closed/my zones/zones.")} >= {"shp", "dbf", "prj"}


@pytest.mark.parametrize("bucket", WAYS)
def test_other_rasters(bucket, clouds, home, monkeypatch, raster, expected, tmp_path):
    zarr = pytest.importorskip("zarr")
    lend(clouds, monkeypatch)
    in_a_connection_string(clouds, home, monkeypatch.setenv)
    as_text_in_environment(clouds, home, monkeypatch.setenv)
    with rasterio.open(raster) as dataset:
        values = dataset.read(1)
    array = zarr.create_array(tmp_path / "dem.zarr", shape=values.shape, chunks=(100, 100), dtype="f4")
    array[:] = values
    array.attrs.update(transform=[10, 0, 500_000, 0, -10, 6_000_000], crs=CRS)
    engine = Skarve()
    with engine.infuse(str(raster)) as source:
        engine.compile_source(str(tmp_path / "dem.skv"), source=source.id)
    for path in tmp_path.rglob("*"):
        if path.is_file():
            clouds.files["closed", f"some #1/{path.relative_to(tmp_path).as_posix()}"] = path.read_bytes()
    for name in ("dem.zarr", "dem.zarr/", "dem.skv", "d?m.zarr"):
        check(clouds, f"{bucket}/some #1/{name}", expected)

    # A source that stays open has to stay the same.
    clouds.requests.clear()
    with engine.infuse(f"{bucket}/dem.tif") as source:
        found = source.carve(ZONES[0], metrics=["mean"])["bands"][0]["coverage_weighted_mean"]
        assert found == pytest.approx(expected["mean"][0])
        assert any("if-match" in headers for *_, headers in clouds.requests)
        clouds.files["closed", "dem.tif"] += b"changed"
        with pytest.raises(EngineError):
            source.carve(ZONES[-1], metrics=["mean"])


def test_servers_cannot_lead_to_buckets(clouds, monkeypatch, tmp_path):
    """Otherwise everybody could use the keys of this computer, whose addresses a program accepts."""
    lend(clouds, monkeypatch)
    clouds.moved = "s3://closed/dem.tif"
    with pytest.raises(EngineError, match="after a redirect"):
        zonal_stats(ZONES, f"{clouds.url}/moved", STATS)
    assert not clouds.asked("/s3/")


def test_keys_of_the_caller(clouds, expected, monkeypatch):
    """Whoever sends own headers does not need others."""
    clouds.tokens = {"by hand"}
    monkeypatch.setenv("MY_TOKEN", "Bearer by hand")
    http = {"header_env": {"Authorization": "MY_TOKEN"}}
    check(clouds, {"location": "gs://closed/dem.tif", "http": http}, expected)
    assert {headers["authorization"] for *_, headers in clouds.requests} == {"Bearer by hand"}


def test_keys_of_rasterio(clouds, expected, monkeypatch):
    """Somebody can have given their keys to nobody else."""
    monkeypatch.delenv("AZURE_STORAGE_CONNECTION_STRING")
    text = f"AccountName={ACCOUNT};AccountKey={ACCOUNT_KEY};BlobEndpoint={clouds.url}/az/{ACCOUNT}"
    clouds.files["closed", "notes.tif"] = b"This is not a raster."
    with pytest.raises(EngineError, match="does not say the storage account"):
        zonal_stats(ZONES, "az://closed/dem.tif", STATS)
    with rasterio.Env(AzureSession(azure_storage_connection_string=text)):
        check(clouds, "az://closed/dem.tif", expected)
        with pytest.raises(EngineError, match="does not say the storage account.*, and rasterio cannot read it either"):
            zonal_stats(ZONES, "az://closed/notes.tif", STATS)
