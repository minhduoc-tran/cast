"""Developer tools for independent native Cast extensions. Python 3.9+, no pip packages."""
import argparse
import base64
import ctypes
import hashlib
import fcntl
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import zipfile

ROOT = Path(__file__).resolve().parents[1]
PLUGINS = ROOT / "plugins"
PREFIX = "io.github.minhduoc-tran.cast."
OUTPUT = ROOT / "bundle" / "plugins"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def folder(slug):
    require(re.fullmatch(r"[a-z0-9][a-z0-9-]{0,63}", slug), "Expected a lowercase plugin slug")
    path = PLUGINS / slug
    require(slug != "all", "The slug all is reserved for registry bootstrap")
    require(not path.is_symlink(), "Plugin folders cannot be symlinks")
    return path


def create(slug):
    path = folder(slug)
    name = slug.replace("-", " ").title()
    template = ROOT / "scripts/plugin-template"
    path.mkdir()
    (path / "Sources").mkdir()
    shutil.copyfile(template / "AppMain.swift", path / "Sources/AppMain.swift")
    shutil.copyfile(template / "Icon.swift", path / "Icon.swift")
    info = dict(CFBundleName=name, CFBundleDisplayName=name, CFBundleIdentifier=PREFIX + slug,
                CFBundleExecutable="Plugin", CFBundleIconFile="Plugin.icns", CFBundlePackageType="APPL",
                CFBundleShortVersionString="1.0.0", CFBundleVersion="1", LSMinimumSystemVersion="13.0",
                LSUIElement=True, NSHighResolutionCapable=True, NSPrincipalClass="NSApplication")
    (path / "Info.plist").write_bytes(plistlib.dumps(info))
    (path / "CastCommands.plist").write_bytes(plistlib.dumps({"hello": f"Hello from {name}"}))
    (path / "plugin.json").write_text(json.dumps({"description": f"Open {name}."}, indent=2) + "\n")
    print(f"Created {path}\nNext: ./cast plugin dev {slug}")


def metadata(slug):
    path = folder(slug)
    info = plistlib.loads((path / "Info.plist").read_bytes())
    name, version = info["CFBundleName"], info["CFBundleShortVersionString"]
    require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9 ._-]{0,79}", name) and name == name.strip(), "Invalid name")
    require(info["CFBundleIdentifier"] == PREFIX + slug, "Bundle ID must be " + PREFIX + slug)
    require(re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) and all(
        str(int(n)) == n and int(n) < 2**32 for n in version.split(".")), "Expected version x.y.z")
    for key in ("CFBundleIconFile", "CFBundleExecutable"):
        require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]*", info[key]), "Invalid " + key)
    commands = path / "CastCommands.plist"
    require(commands.stat().st_size <= 32768, "Command manifest too large")
    manifest = plistlib.loads(commands.read_bytes())
    require(0 < len(manifest) <= 32, "Expected 1–32 commands")
    for key, value in manifest.items():
        require(re.fullmatch(r"[a-z0-9-]{1,64}", key) and 0 < len(value.strip()) <= 120
                and value.isprintable(), "Invalid command " + key)
    desc = json.loads((path / "plugin.json").read_text())
    require(desc["description"].strip(), "Missing description")
    result = dict(name=name, version=version, bundle_id=PREFIX + slug)
    for key in ("description", "description_vi"):
        value = desc.get(key, "")
        require(len(value.encode()) <= 800 and value.isprintable(), "Invalid " + key)
        result[key] = value
    for key in ("changes", "changes_vi"):
        if key in desc:
            value = desc[key]
            require(isinstance(value, str) and value.strip() and len(value.encode()) <= 4096
                    and value.replace("\n", "").isprintable(), "Invalid " + key)
            result[key] = value
    if "impact" in desc:
        require(desc["impact"] in ("patch", "minor", "major"), "Invalid impact")
        result["impact"] = desc["impact"]
    return result


def compile_app(slug, stage, dev=False):
    item = metadata(slug)
    subprocess.run(["bash", PLUGINS / "build.sh", slug, "--dev" if dev else "--stage", stage], check=True)
    app = stage / (item["name"] + ".app")
    subprocess.run(["codesign", "--verify", "--deep", "--strict", app], check=True)
    return item, app


def package(slug, out):
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp)
        item, app = compile_app(slug, stage)
        archive = stage / "plugin.zip"
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as writer:
            for file in sorted(app.rglob("*")):
                require(not file.is_symlink(), "Symlinks are not supported")
                if file.is_file():
                    writer.write(file, file.relative_to(stage))
        item["icon"] = base64.b64encode((stage / "icon.png").read_bytes()).decode()
        require(len(item["icon"]) <= 100000, "Icon too large")
        item["size"] = archive.stat().st_size
        item["sha256"] = hashlib.sha256(archive.read_bytes()).hexdigest()
        out.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(archive, out / (item["sha256"] + ".zip"))
        return item


def merge(index, item, release=False):
    require(index["schema"] == 1, "Unsupported registry schema")
    entries = index["plugins"]
    key = item["bundle_id"]
    for i, other in enumerate(entries):
        if other["bundle_id"] == key:
            require(other["name"] == item["name"], "Plugin names must remain stable")
            if release:
                old, new = (tuple(map(int, p["version"].split("."))) for p in (other, item))
                require(new > old, "Increment CFBundleShortVersionString before publishing " + key)
            entries[i] = item
            return
        require(other["name"].lower() != item["name"].lower(), "Duplicate plugin name")
    entries.append(item)


def write_index(path, index):
    data = json.dumps(index, ensure_ascii=False, indent=2) + "\n"
    require(len(index["plugins"]) <= 512 and len(data.encode()) <= 8 * 1024**2, "Registry too large")
    with tempfile.NamedTemporaryFile(mode="w", dir=path.parent, delete=False) as temp:
        temp.write(data)
    os.replace(temp.name, path)


def build(slug, out):
    item = package(slug, out)
    path = out / "registry.json"
    # Concurrent local builds can compile freely. Only the index merge needs a lock.
    with (out / ".registry.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        index = json.loads(path.read_text()) if path.is_file() else {"schema": 1, "plugins": []}
        merge(index, item)
        write_index(path, index)
    print(f"{item['name']} {item['version']} -> {path}")


def fingerprint(slug):
    source = folder(slug)
    files = []
    for path in sorted(source.rglob("*")):
        if path.name.startswith(".") or not path.is_file():
            continue
        try:
            files.append((path, path.stat().st_mtime_ns))
        except FileNotFoundError:
            pass  # Editors replace files during an atomic save.
    return files


def dev_bundle(slug, stage):
    item, app = compile_app(slug, stage, dev=True)
    path = app / "Contents/Info.plist"
    info = plistlib.loads(path.read_bytes())
    info["CFBundleName"] = info["CFBundleDisplayName"] = item["name"] + " (Dev)"
    info["CFBundleIdentifier"] = PREFIX + "dev." + slug
    path.write_bytes(plistlib.dumps(info))
    commands = app / "Contents/Resources/CastCommands.plist"
    manifest = plistlib.loads(commands.read_bytes())
    commands.write_bytes(plistlib.dumps({k: ("Dev · " + v)[:120] for k, v in manifest.items()}))
    subprocess.run(["codesign", "--force", "--sign", "-", app], check=True)
    subprocess.run(["codesign", "--verify", "--deep", "--strict", app], check=True)
    return app, info["CFBundleExecutable"]


def stop(child):
    if child and child.poll() is None:
        child.terminate()
        child.wait(timeout=5)


def watch(slug, launch):
    # Own one transient bundle. Never replace an installed release or another session's files.
    root = Path.home() / "Applications/Cast Plugins"
    root.mkdir(parents=True, exist_ok=True)
    target = root / (metadata(slug)["name"] + " (Dev).app")
    require(not os.path.lexists(target), f"{target} already exists. Check the other dev session first.")
    previous = child = owned = None
    rename = ctypes.CDLL(None, use_errno=True).renamex_np
    rename.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_uint]
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))
    print(f"Watching {folder(slug)}. Ctrl-C to stop.", flush=True)
    try:
        while True:
            current = fingerprint(slug)
            if current != previous:
                previous = current
                with tempfile.TemporaryDirectory(dir=root, prefix=".cast-install-") as temp:
                    try:
                        app, executable = dev_bundle(slug, Path(temp))
                    except (ValueError, KeyError, OSError, TypeError, plistlib.InvalidFileException,
                            subprocess.CalledProcessError) as error:
                        print(f"Build failed: {error}. Waiting for edits.", file=sys.stderr)
                    else:
                        if owned is not None:
                            require(target.lstat().st_ino == owned, "Dev bundle replaced externally")
                        stop(child)
                        # RENAME_SWAP for reloads, RENAME_EXCL on first publication.
                        if rename(os.fsencode(app), os.fsencode(target), 2 if owned else 4):
                            raise OSError(ctypes.get_errno(), "Cannot activate dev bundle")
                        owned = target.lstat().st_ino
                        if launch:
                            child = subprocess.Popen([target / "Contents/MacOS" / executable])
                        print(f"Ready: {target}", flush=True)
            time.sleep(0.5)
    finally:
        stop(child)
        if owned and os.path.lexists(target) and target.lstat().st_ino == owned:
            shutil.rmtree(target)


def main():
    parser = argparse.ArgumentParser(prog="cast")
    sub = parser.add_subparsers(required=True).add_parser("plugin").add_subparsers(dest="action", required=True)
    for action in ("create", "dev", "check", "build", "publish"):
        cmd = sub.add_parser(action)
        cmd.add_argument("slug")
        if action == "dev":
            cmd.add_argument("--no-launch", action="store_true", help="Build and register commands without opening the app")
        if action == "build":
            cmd.add_argument("--out", type=Path, default=OUTPUT)
    args = parser.parse_args()
    slug = args.slug
    if args.action == "create":
        create(slug)
    elif args.action == "dev":
        watch(slug, not args.no_launch)
    elif args.action == "check":
        print(json.dumps(metadata(slug), ensure_ascii=False, indent=2))
    elif args.action == "build":
        build(slug, args.out.resolve())
    elif args.action == "publish":
        metadata(slug)
        subprocess.run(["gh", "workflow", "run", "plugins.yml", "--ref", "main", "-f", f"plugin={slug}"],
                       cwd=ROOT, check=True)


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
    except (ValueError, KeyError, TypeError, OSError, plistlib.InvalidFileException,
            subprocess.SubprocessError) as error:
        sys.exit(f"cast plugin: {error}")
