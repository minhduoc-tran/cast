"""Select changed plugins and merge checked packages in a separate, trusted CI job."""
import hashlib
import json
import os
from pathlib import Path
import plistlib
import stat
import subprocess
import sys
import tempfile
import zipfile

from plugins import PLUGINS, folder, merge, metadata, require, write_index

TAG = "cast-plugins"


def changed(event, ref):
    if ref == "workflow_dispatch":
        requested = event["inputs"]["plugin"]
        if requested != "all":
            folder(requested)
            return [requested]
        return sorted(p.parent.name for p in PLUGINS.glob("*/plugin.json"))
    base = event["pull_request"]["base"]["sha"] if ref == "pull_request" else event["before"]
    diff = subprocess.check_output(["git", "diff", "--name-only", "-z", base, "HEAD", "--", "plugins"])
    names = set()
    for path in diff.decode().split("\0"):
        parts = Path(path).parts
        if len(parts) < 3 or parts[-1].endswith(".md"):
            continue
        if folder(parts[1]).is_dir():
            names.add(parts[1])
    return sorted(names)


def verify(slug, directory):
    # No plugin-provided scripts, binaries or build steps run in the publish job.
    entry, = json.loads((directory / "registry.json").read_text())["plugins"]
    expected = metadata(slug)
    require({k: entry[k] for k in expected} == expected, "Artifact does not match plugin metadata")
    digest = entry["sha256"]
    require(len(digest) == 64 and all(c in "0123456789abcdef" for c in digest), "Invalid digest")
    archive = directory / (digest + ".zip")
    require(archive.stat().st_size <= 100 * 1024**2, "Archive too large")
    require(hashlib.sha256(archive.read_bytes()).hexdigest() == digest, "Artifact checksum mismatch")
    require(isinstance(entry["icon"], str) and len(entry["icon"]) <= 100000, "Invalid icon")
    with zipfile.ZipFile(archive) as files:
        prefix = expected["name"] + ".app/Contents/"
        require(len(files.infolist()) <= 4096 and sum(z.file_size for z in files.infolist()) <= 256 * 1024**2,
                "Unpacked plugin too large")
        for info in files.infolist():
            require(info.filename.startswith(prefix) and ".." not in Path(info.filename).parts
                    and not stat.S_ISLNK(info.external_attr >> 16), "Unexpected archive entry")
        for name in ("Info.plist", "CastCommands.plist"):
            path = "Resources/" + name if name == "CastCommands.plist" else name
            require(plistlib.loads(files.read(prefix + path)) == plistlib.loads((folder(slug) / name).read_bytes()),
                    "Manifest differs from the reviewed source")
    return dict(expected, sha256=digest, icon=entry["icon"], size=archive.stat().st_size), archive


def add_release_notes(entry, slug):
    """Use a plugin-specific commit summary when the author omitted release notes."""
    if entry.get("changes") or entry.get("changes_vi"):
        return
    result = subprocess.run(
        ["git", "log", "-1", "--format=%s", "--", "plugins/" + slug],
        capture_output=True, text=True, errors="replace",
    )
    subject = result.stdout.strip()[:420]
    if result.returncode == 0 and subject and subject.isprintable():
        entry["changes"] = subject


def publish(slugs, downloads, stage):
    def gh(*args):
        return subprocess.check_output(["gh", "release", *args], text=True)
    try:
        release = json.loads(gh("view", TAG, "--json", "assets,isPrerelease"))
        require(release["isPrerelease"], "Refusing to modify a Cast app release")
        assets = {a["name"] for a in release["assets"]}
    except subprocess.CalledProcessError:
        # If the read failed for any reason except a missing release this fails closed.
        gh("create", TAG, "--target", os.environ["GITHUB_SHA"], "--prerelease", "--latest=false",
           "--title", "Cast plugin registry", "--notes", "Independent macOS extension packages.")
        assets = set()
    path = stage / "registry.json"
    if "registry.json" in assets:
        gh("download", TAG, "--pattern", path.name, "--dir", stage)
        index = json.loads(path.read_text())
    else:
        require(not assets, "Missing registry on an existing release. Restore registry.json before publishing.")
        index = {"schema": 1, "plugins": []}
    errors = []
    updates = []
    for slug in slugs:
        try:
            entry, archive = verify(slug, downloads / ("package-" + slug))
            if any(p["bundle_id"] == entry["bundle_id"] and p["version"] == entry["version"] for p in index["plugins"]):
                print("Already published", slug, entry["version"])
                continue
            add_release_notes(entry, slug)
            merge(index, entry, release=True)
            updates.append(archive)
        except Exception as error:
            errors.append(f"{slug}: {error}")
    if updates:
        write_index(path, index)
        for archive in updates:
            if archive.name not in assets:
                gh("upload", TAG, archive)
        gh("upload", TAG, path, "--clobber")
    require(not errors, "\n".join(errors))


if __name__ == "__main__":
    if sys.argv[1] == "select":
        result = changed(json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text()), os.environ["GITHUB_EVENT_NAME"])
        print("plugins=" + json.dumps(result, separators=(",", ":")))
    elif sys.argv[1] == "publish":
        with tempfile.TemporaryDirectory() as tmp:
            publish(json.loads(os.environ["SLUGS"]), Path(sys.argv[2]), Path(tmp))
    else:
        verify(sys.argv[2], Path(sys.argv[3]))
