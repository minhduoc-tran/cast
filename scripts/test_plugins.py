"""No credentials, release writes or changes to the developer's installed plugins."""
import json
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import tempfile
import time
import unittest
from unittest.mock import patch

import plugins
import plugin_registry


class Plugins(unittest.TestCase):
    def test_registry_isolates_updates_and_rejects_duplicate_names(self):
        first = dict(name="Demo", version="1.0.0", bundle_id="one")
        second = dict(name="Other", version="2.0.0", bundle_id="two")
        index = {"schema": 1, "plugins": [first, second]}
        for bad in (dict(first, version="0.9.0"), dict(first, name="Other"), dict(first, bundle_id="three")):
            with self.assertRaises(ValueError):
                plugins.merge(index, bad, release=True)
        plugins.merge(index, dict(first, version="1.0.1"), release=True)
        self.assertEqual(index["plugins"][1], second)
        self.assertEqual(index["plugins"][0]["version"], "1.0.1")

    def test_plugin_specific_notes_fallback(self):
        with patch("subprocess.run", return_value=subprocess.CompletedProcess([], 0, "Improve history\n")) as git:
            entry = {"changes_vi": "Cải tiến lịch sử"}
            plugin_registry.add_release_notes(entry, "demo")
            git.assert_not_called()
            other = {}
            plugin_registry.add_release_notes(other, "demo")
            self.assertEqual(git.call_args.args[0][-1], "plugins/demo")
            self.assertEqual(other["changes"], "Improve history")

    def test_scope(self):
        with self.assertRaises(ValueError):
            plugins.folder("../another")
        self.assertEqual(plugin_registry.changed({"inputs": {"plugin": "demo"}}, "workflow_dispatch"), ["demo"])
        with patch("subprocess.check_output", return_value=b"plugins/demo/Info.plist\0plugins/other/README.md\0"):
            with patch.object(plugin_registry, "folder", return_value=Path(".")):
                self.assertEqual(plugin_registry.changed({"before": "base"}, "push"), ["demo"])

    def test_dev_watch_and_distribution(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "scripts").mkdir()
            (root / "plugins").mkdir()
            for src in ("cast", "scripts/plugins.py", "plugins/build.sh"):
                shutil.copy(plugins.ROOT / src, root / src)
            shutil.copytree(plugins.ROOT / "scripts/plugin-template", root / "scripts/plugin-template")
            env = dict(os.environ, HOME=temp)

            def cmd(action):
                return [root / "cast", "plugin", action, "demo"]

            subprocess.run(cmd("create"), env=env, check=True)
            manifest = root / "plugins/demo/plugin.json"
            data = json.loads(manifest.read_text())
            data.update(changes="Fix search", changes_vi="Sửa tìm kiếm\nThêm bộ lọc", impact="minor")
            manifest.write_text(json.dumps(data))
            subprocess.run(cmd("build"), env=env, check=True)
            with patch.object(plugins, "PLUGINS", root / "plugins"):
                item, archive = plugin_registry.verify("demo", root / "bundle/plugins")
                self.assertEqual(item["name"], "Demo")
                self.assertEqual(item["size"], archive.stat().st_size)
                for key in ("changes", "changes_vi", "impact"):
                    self.assertEqual(item[key], data[key])
                archive.write_bytes(b"corrupt")
                with self.assertRaises(ValueError):
                    plugin_registry.verify("demo", archive.parent)

            installed = root / "Applications/Cast Plugins/Demo.app"
            installed.mkdir(parents=True)
            saved = installed.stat().st_ino
            dev = installed.with_name("Demo (Dev).app")
            source = root / "plugins/demo/Sources/AppMain.swift"
            code = source.read_text()
            with (root / "dev.log").open("w") as log:
                process = subprocess.Popen(cmd("dev") + ["--no-launch"], env=env, stdout=log, stderr=log)
                def wait_for(condition):
                    for _ in range(400):
                        if process.poll() is not None:
                            break
                        if condition():
                            return
                        time.sleep(0.1)
                    self.fail((root / "dev.log").read_text())
                try:
                    wait_for(dev.exists)
                    before = dev.stat().st_ino
                    info = plistlib.loads((dev / "Contents/Info.plist").read_bytes())
                    self.assertEqual(info["CFBundleIdentifier"], plugins.PREFIX + "dev.demo")
                    source.write_text("compile failure")
                    wait_for(lambda: "Build failed" in (root / "dev.log").read_text())
                    self.assertEqual(before, dev.stat().st_ino)
                    source.write_text(code.replace("Received", "Reloaded"))
                    wait_for(lambda: dev.stat().st_ino != before)
                finally:
                    process.terminate()
                    process.wait(timeout=15)
            self.assertFalse(dev.exists())
            self.assertEqual(saved, installed.stat().st_ino)


if __name__ == "__main__":
    unittest.main()
