"""Publish the already tested jars through the Maven Central publisher API.

Only the tag-guarded workflow calls main. Credentials stay in the environment.
"""

import base64
import hashlib
import io
import json
import os
import time
import tomllib
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path
from typing import BinaryIO

ROOT = Path(__file__).resolve().parent
SECRETS = (
    "MAVEN_CENTRAL_USERNAME",
    "MAVEN_CENTRAL_PASSWORD",
    "MAVEN_GPG_PRIVATE_KEY",
    "MAVEN_GPG_PASSPHRASE",
)


def _open(request: str | urllib.request.Request, timeout: int) -> BinaryIO:
    url = request if isinstance(request, str) else request.full_url
    parsed = urllib.parse.urlsplit(url)
    if parsed.scheme != "https" or parsed.netloc not in {
        "repo.maven.apache.org",
        "central.sonatype.com",
    }:
        message = "Only the HTTPS Maven Central endpoints are permitted"
        raise ValueError(message)
    return urllib.request.build_opener().open(request, timeout=timeout)


def exists(url: str) -> bool:
    """Only a 404 means that publication may proceed; other failures stop it."""
    try:
        with _open(url, timeout=30):
            return True
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return False
        raise


def main() -> None:
    """Validate the release identity and upload the signed, tested files."""
    version = tomllib.loads((ROOT.parent / "Cargo.toml").read_text())["package"]["version"]
    if (
        os.environ.get("GITHUB_EVENT_NAME") != "push"
        or os.environ.get("GITHUB_REF") != f"refs/tags/v{version}"
    ):
        message = "Maven Central publication requires the matching v* tag push"
        raise SystemExit(message)
    missing = [key for key in SECRETS if not os.environ.get(key)]
    if missing:
        message = "Maven Central secrets are not set: " + ", ".join(missing)
        raise SystemExit(message)
    artifact = f"ricemath-fluid-channel-{version}"
    location = f"com/ricemath/ricemath-fluid-channel/{version}/"
    if exists(f"https://repo.maven.apache.org/maven2/{location}{artifact}.pom"):
        print("skip")
        return
    if os.environ.get("FLUIDCHANNEL_PUBLISH_CHECK") == "1":
        print("publish")
        return
    files = {
        f"{artifact}{suffix}.jar": (ROOT / "target" / f"{artifact}{suffix}.jar").read_bytes()
        for suffix in ("", "-sources", "-javadoc")
    }
    files[f"{artifact}.pom"] = (ROOT / "pom.xml").read_bytes()
    for name in list(files):
        files[name + ".asc"] = (ROOT / "target" / (name + ".asc")).read_bytes()
    output = io.BytesIO()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as bundle:
        for name, content in files.items():
            bundle.writestr(location + name, content)
            for algorithm in ("md5", "sha1", "sha256", "sha512"):
                digest = hashlib.new(algorithm, content, usedforsecurity=False).hexdigest()
                bundle.writestr(location + name + "." + algorithm, digest)
    boundary = "fluidchannel-" + os.urandom(16).hex()
    body = (
        f'--{boundary}\r\nContent-Disposition: form-data; name="bundle"; filename="bundle.zip"\r\n'
        "Content-Type: application/zip\r\n\r\n"
    ).encode() + output.getvalue()
    body += f"\r\n--{boundary}--\r\n".encode()
    credentials = os.environ["MAVEN_CENTRAL_USERNAME"] + ":" + os.environ["MAVEN_CENTRAL_PASSWORD"]
    token = base64.b64encode(credentials.encode()).decode()
    query = urllib.parse.urlencode({"name": artifact, "publishingType": "AUTOMATIC"})
    request = urllib.request.Request(
        "https://central.sonatype.com/api/v1/publisher/upload?" + query,
        data=body,
        method="POST",
        headers={
            "Authorization": "Bearer " + token,
            "Content-Type": "multipart/form-data; boundary=" + boundary,
        },
    )
    with _open(request, timeout=120) as response:
        deployment = response.read().decode().strip()
    print("Maven Central deployment: " + deployment)
    _wait_for_publication(deployment, token, version)


def _wait_for_publication(deployment: str, token: str, version: str) -> None:
    status_url = "https://central.sonatype.com/api/v1/publisher/status?" + urllib.parse.urlencode(
        {"id": deployment}
    )
    for _ in range(120):
        status = urllib.request.Request(
            status_url, data=b"", method="POST", headers={"Authorization": "Bearer " + token}
        )
        with _open(status, timeout=30) as response:
            state = json.load(response)
        if state.get("deploymentState") == "PUBLISHED":
            print(f"Maven Central published version {version}")
            return
        if state.get("deploymentState") == "FAILED":
            message = "Maven Central rejected the deployment: " + json.dumps(
                state.get("errors", {})
            )
            raise SystemExit(message)
        time.sleep(10)
    message = "Maven Central publication did not complete within 20 minutes"
    raise SystemExit(message)


if __name__ == "__main__":
    main()
