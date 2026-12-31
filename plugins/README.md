# Contributing a Cast plugin

Plugins are native Apple Silicon macOS apps. Cast reads their command
manifests and launches them in their own processes. A plugin does not link to
the launcher. Native plugins can access files and services available to the
user, so review code, helper builds and permissions before running a checkout.
A separate process and bundle identifier provide no filesystem sandbox.

## Start from a checkout

Use macOS 13+, Xcode Command Line Tools and Python 3.9+. The contributor
command lives at the repository root. There is no need to install Rust,
change Cargo.toml or rebuild Cast to write a plugin.

```sh
./cast plugin create my-plugin
./cast plugin check my-plugin
./cast plugin dev my-plugin
```

Edit `plugins/my-plugin/Sources/AppMain.swift` and save. Dev watches only
this plugin. The first successful build registers `My Plugin (Dev).app`
under `~/Applications/Cast Plugins/`. Search for `Dev · Hello from My Plugin`
in Cast. Use `--no-launch` to register the app without opening it on each
save. In older launchers, use **Reload Config** to discover new commands.

The watcher stages an ad hoc signed bundle, stops its own child process and
swaps the development copy only after a successful build. A compile failure
leaves the last working copy available. Ctrl-C removes the session's bundle.
If a process was killed abruptly, inspect any leftover development copy
before removing it. The CLI refuses to replace an existing copy on startup.
The dev ID is `io.github.minhduoc-tran.cast.dev.my-plugin`. Use
`Bundle.main.bundleIdentifier` when choosing a directory for persistent
data to keep the development profile separate. Test data should be disposable.

## Plugin contract

Keep a contribution inside `plugins/<slug>/`. Use lowercase letters, digits
and hyphens for the slug. Use an ASCII display name unique across plugins.

| File | Purpose |
| --- | --- |
| `Info.plist` | Optional `CastKeywords`, an array of up to 32 other words the app is found by. Stable name, bundle ID `io.github.minhduoc-tran.cast.<slug>`, executable, version in `x.y.z` format and any macOS usage strings |
| `plugin.json` | English `description` and optional Vietnamese `description_vi` |
| `CastCommands.plist` | Dictionary of up to 32 stable command IDs and human-readable titles, up to 32 KiB |
| `Sources/*.swift` | Swift sources with one `@main` entry point |
| `Icon.swift` | Draws the app icon set into the directory passed as its first argument |
| `Bridge/build.sh` | Optional helper build, receives the staged app path |
| `Bridge/library.sh` | Optional static library for `Sources`: builds it and prints its path (Quick Notes links Cast's Rust code) |
| `test.sh` | Optional tests run by the plugin workflow |

Cast opens `cast-plugin://command/<id>` with that specific app. Validate
the scheme, host and supported IDs in the app delegate. Handle both first
launch and subsequent URL events. Never interpret a command ID as shell code.

## Test the complete install flow

```sh
./cast plugin build my-plugin
CAST_PLUGIN_MIRROR="$PWD/bundle/plugins" cargo run -p cast-desktop
```

Build writes one ZIP named by its SHA-256 and merges one entry into
`bundle/plugins/registry.json`. Debug builds can use this directory as
a local mirror. Release builds ignore that override. Click **Refresh** in
Settings → Extensions after rebuilding a local package. Installing from
this UI targets the real plugin folder. To test installation in a temporary
location instead, run the following from the repository root.

```sh
CAST_PLUGIN_MIRROR="$PWD/bundle/plugins" cargo test -p cast-desktop registry_packages -- --ignored --nocapture
python3 scripts/test_plugins.py
```

The existing `./plugins/build.sh my-plugin` still produces a standalone PKG
and ZIP for manual installation. The API Client helper needs Go 1.24.1+.

## Releases

When bumping a plugin version, update its notes in `plugin.json`. For example,
add these optional fields alongside `description` and `description_vi`.

```json
{
  "changes": "Save palettes by project.\nCopy colors from history.",
  "changes_vi": "Lưu bảng màu theo dự án.\nSao chép mã màu từ lịch sử.",
  "impact": "minor"
}
```

Each line becomes a bullet. Keep each language under 4096 UTF-8 bytes.
Cast uses the other language if only one is available. If both are omitted,
the publisher uses the latest commit title for this plugin. Omit `impact` to
infer the level from the version change, or supply `patch`, `minor` or
`major`. The registry computes the download size from the ZIP.

1. Keep the folder slug, bundle ID and app name stable. Increment
   `CFBundleShortVersionString` for each release. Test locally and submit
   a PR with the plugin source, tests, permissions and any dependencies.
2. The Plugins workflow checks each changed plugin on its own runner with
   read-only repository permissions. Pull requests never publish anything.
3. After merge to main, a separate job validates the artifacts against the
   reviewed manifests and publishes new versions to the `cast-plugins`
   prerelease. It uploads immutable ZIPs first, then replaces the index.
   An already published version is skipped. Only the release job has a
   repository write token. The Cast app signing certificate is never used.
4. For first setup or a retry, a maintainer can run the Plugins workflow
   on main with `all`, or `./cast plugin publish my-plugin` with the GitHub
   CLI. The publish command dispatches a build of the merged source on main.
   It does not push local changes.

The launcher fetches the index from the Cast project's fixed GitHub release
over HTTPS. It caches the last valid index, downloads packages only on
request, checks SHA-256 and rejects unsafe archive paths, symlinks, wrong
bundle IDs, mismatched versions, empty command sets and invalid code
signatures. Updates stage the verified copy before asking the old app to
quit. Ad hoc signatures check bundle integrity. Trust in the publisher comes
from control of the repository and the registry release. Review changes to
CI and publishing scripts separately from plugin changes.
