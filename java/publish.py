"""Publish the already tested jars through the Maven Central publisher API.

Only the tag-guarded workflow calls main. Credentials stay in the environment.
"""

import base64
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
import zipfile

ROOT = Path(__file__).resolve().parent
NAMESPACE = {"m": "http://maven.apache.org/POM/4.0.0"}
SECRETS = ("MAVEN_CENTRAL_USERNAME", "MAVEN_CENTRAL_PASSWORD",
           "MAVEN_GPG_PRIVATE_KEY", "MAVEN_GPG_PASSPHRASE")


def exists(url):
    """Only a 404 means that publication may proceed; other failures stop it."""
    try:
        with urllib.request.urlopen(url, timeout=30):
            return True
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return False
        raise


def main():
    """Validate the release identity, sign the tested files, then upload one bundle."""
    pom = ET.parse(ROOT / "pom.xml").getroot()
    version = pom.findtext("m:version", namespaces=NAMESPACE)
    if os.environ.get("GITHUB_EVENT_NAME") != "push" or os.environ.get("GITHUB_REF") != f"refs/tags/v{version}":
        raise SystemExit("Maven Central publication requires the matching v* tag push")
    missing = [key for key in SECRETS if not os.environ.get(key)]
    if missing:
        raise SystemExit("Maven Central secrets are not set: " + ", ".join(missing))
    artifact = f"ricemath-fluid-channel-{version}"
    location = f"com/ricemath/ricemath-fluid-channel/{version}/"
    if exists(f"https://repo.maven.apache.org/maven2/{location}{artifact}.pom"):
        print(f"Maven Central already has version {version}; nothing to publish")
        return
    files = {f"{artifact}{suffix}.jar": (ROOT / "target" / f"{artifact}{suffix}.jar").read_bytes()
             for suffix in ("", "-sources", "-javadoc")}
    files[f"{artifact}.pom"] = (ROOT / "pom.xml").read_bytes()
    with tempfile.TemporaryDirectory(prefix="fluid-channel-sign-") as directory:
        home = Path(directory)
        key = os.environ["MAVEN_GPG_PRIVATE_KEY"].encode()
        subprocess.run(["gpg", "--homedir", directory, "--batch", "--import"], input=key,
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for name, content in list(files.items()):
            source = home / name
            source.write_bytes(content)
            subprocess.run(["gpg", "--homedir", directory, "--batch", "--yes", "--armor",
                            "--pinentry-mode", "loopback", "--passphrase-fd", "0",
                            "--detach-sign", str(source)],
                           input=os.environ["MAVEN_GPG_PASSPHRASE"].encode() + b"\n", check=True,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            files[name + ".asc"] = source.with_name(name + ".asc").read_bytes()
    output = io.BytesIO()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as bundle:
        for name, content in files.items():
            bundle.writestr(location + name, content)
            for algorithm in ("md5", "sha1", "sha256", "sha512"):
                digest = hashlib.new(algorithm, content, usedforsecurity=False).hexdigest()
                bundle.writestr(location + name + "." + algorithm, digest)
    boundary = "fluidchannel-" + os.urandom(16).hex()
    body = (f'--{boundary}\r\nContent-Disposition: form-data; name="bundle"; filename="bundle.zip"\r\n'
            'Content-Type: application/zip\r\n\r\n').encode() + output.getvalue()
    body += f"\r\n--{boundary}--\r\n".encode()
    credentials = os.environ["MAVEN_CENTRAL_USERNAME"] + ":" + os.environ["MAVEN_CENTRAL_PASSWORD"]
    token = base64.b64encode(credentials.encode()).decode()
    query = urllib.parse.urlencode({"name": artifact, "publishingType": "AUTOMATIC"})
    request = urllib.request.Request("https://central.sonatype.com/api/v1/publisher/upload?" + query,
                                     data=body, method="POST",
                                     headers={"Authorization": "Bearer " + token,
                                              "Content-Type": "multipart/form-data; boundary=" + boundary})
    with urllib.request.urlopen(request, timeout=120) as response:
        deployment = response.read().decode().strip()
    print("Maven Central deployment: " + deployment)
    status_url = "https://central.sonatype.com/api/v1/publisher/status?" + urllib.parse.urlencode({"id": deployment})
    for _ in range(120):
        status = urllib.request.Request(status_url, data=b"", method="POST",
                                        headers={"Authorization": "Bearer " + token})
        with urllib.request.urlopen(status, timeout=30) as response:
            state = json.load(response)
        if state.get("deploymentState") == "PUBLISHED":
            print(f"Maven Central published version {version}")
            return
        if state.get("deploymentState") == "FAILED":
            raise SystemExit("Maven Central rejected the deployment: " + json.dumps(state.get("errors", {})))
        time.sleep(10)
    raise SystemExit("Maven Central publication did not complete within 20 minutes")


if __name__ == "__main__":
    main()
