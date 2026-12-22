# The brand layer

Atelier Gate is ArtCraft Launcher with a different name on the door, pointed at the Nation's own
apps. We keep the change small on purpose: upstream lands changes often, and every file we touch
is a file that can conflict when we pull them in.

**Renamed (what a person sees):** the window title, header (the Gate mark and "Atelier", in
every logo style of Settings › Appearance; `crates/ui-egui/src/brand.rs`), the
footer's Nation icon (where upstream shows Discord), Settings, the tray / menu-bar menu and tooltip, notifications, the
"start when I log in" entry, messages, the Russian and Chinese catalogs, the app names in the
catalog (Pigment, Quill, Reel, Lens, Seal, Prism, Press, Scribe, Podium, Ledger, Blueprint,
Frequency) and their icons, every link (the Nation's site, each app's page at
`aetherionnnation.com/atelier/<app>`, the `Aetherion-Nation-Builders` GitHub org; the Discord link
is now "Nation"), Windows file properties, installer and package names, vendor, links and setup
wizard text and art, the browser page, the app and tray icons, the README screenshots, the
User-Agent (`AtelierGate/<version>`), and the settings folder on macOS and Windows
(`Atelier Gate`). The social icons are gone until the Nation lists its accounts in
`catalog::SOCIAL`.

**Changed in what Gate does (so the brand holds):**

- Each app's releases come from the Nation's repo, `Aetherion-Nation-Builders/atelier-<app>`, and
  Gate updates itself from `atelier-gate`. Upstream installs from `storytold/<app>` and would
  replace Gate with ArtCraft Launcher on its first self-update.
- No hosted catalog: upstream can swap its compiled-in app list at startup for a signed catalog
  from getartcraft.com, which lists the storytold apps. `hosted_catalog::ENABLED` is off, so Gate
  never asks for it and always shows its own list (`crates/core/catalog.toml`).
- No release feed: upstream asks ArtCraft's service (`api.storyteller.ai`) first, which describes
  the storytold repos and carries ArtCraft's announcements. `feed::FEED_URL` is unset, so Gate asks
  GitHub directly (hourly per app once everything has loaded). `ARTCRAFT_LAUNCHER_FEED_URL` points Gate at a
  feed if the Nation runs one (since upstream's November changes, only in builds with the
  `local-mirror` feature).
- No announcements: upstream's bell shows ArtCraft's signed notices from getartcraft.com.
  `notices::ENABLED` is off, so Gate never asks for them.
- No getartcraft.com at build time: upstream's core build script downloads ArtCraft's catalog and
  icons; Gate's compiles in its own `catalog.toml` and `assets/app-icons/`.
- App details pictures come from GitHub only (upstream asks getartcraft.com first).
- A repo that can't be read (private, or with no published release) shows its app as "Coming
  soon". Gate installs nothing until the Atelier repos publish releases it can read.

**Not renamed (machine names):** crate and binary names (`artcraft-launcher*`), the
`ai.storyteller.artcraft-launcher` app id (macOS bundle, Flatpak, Linux desktop file, Windows
AppUserModelID, LaunchAgent), release asset names (`artcraft-launcher-<ver>-…`), the apps' machine
ids (`photocraft`… in the catalog and `assets/app-icons/`), the macOS bundle and executable name
(`ArtCraft Launcher.app`, which self-update relies on), the Windows registry key
(`HKCU\Software\Learning Machines LLC\ArtCraft Launcher`) and MSI upgrade code, the portable
data folder (`ArtCraftLauncherData`), the eframe app name, environment variables
(`ARTCRAFT_LAUNCHER_*`), the Linux settings folder, and `AGENTS.md` (upstream's agent guide; this
file overrides it where they differ, e.g. on where downloads come from).

## Where the name lives

| Place | File |
|---|---|
| Apps, repos, links, the feed | `crates/core/catalog.toml` (the twelve apps and their pages, compiled in by `build.rs`), `crates/core/src/catalog.rs`, `crates/core/src/hosted_catalog.rs` (`ENABLED`), `crates/core/src/feed.rs` (`FEED_URL`), `crates/native/src/backend.rs` (`feed_url`) |
| Header, footer, cards, Settings | `crates/ui-egui/src/views.rs`, `dialogs.rs`, `widgets.rs`, `icons.rs` (`gate_mark`) |
| Translations | `crates/ui-egui/src/i18n/ru.tsv`, `zh-CN.tsv` |
| Tray, window, notifications | `apps/artcraft-launcher/src/tray.rs`, `main.rs` |
| Login item, settings folder, User-Agent, messages | `crates/native/src/login.rs`, `paths.rs`, `http.rs`, `backend.rs`, `self_update.rs` |
| Status and source labels | `crates/core/src/status.rs`, `protocol.rs` |
| Windows file properties | `apps/artcraft-launcher/build.rs` |
| macOS bundle | `packaging/macos/Info.plist.in` (display name, copyright; bundle and executable names unchanged) |
| Windows installer | `packaging/windows/artcraft-launcher.wxs`, `.en-us.wxl`, `package.ps1` (wizard art), `sign.ps1`, with its check in `.github/workflows/windows-arm64.yml` |
| Linux desktop entry, AppStream, nfpm | `packaging/linux/ai.storyteller.artcraft-launcher.*`, `nfpm.yaml` |
| Browser build | `apps/artcraft-launcher-web/index.html`, `src/web.rs` |
| Icons | `assets/app-icon/` (ours: `artcraft-launcher.svg` is the master, `packaging/icons.sh` renders the rest), `assets/app-icons/` (each Atelier app's icon) |
| README and NOTICE | README: our header above upstream's feature sections; NOTICE: ours on top of theirs, kept on merge by `.gitattributes` |

## Releases

`release.yml` builds the macOS DMG only for now, on the standard `macos-15` runner, unsigned until
the Apple signing secrets are added; the other platform jobs stay and run when named in the
repository variable `ATELIER_RELEASE_PLATFORMS`. The bundle is `Atelier Gate.app` (the executable
and icon inside keep `ArtCraft Launcher`) on an "Atelier Gate <version>" volume, and the draft is
"Atelier Gate v<version>".

Gate finds and installs a macOS app under its Atelier bundle name first (`Atelier Pigment.app`)
and then upstream's (`PhotoCraft.app`, what releases before each app's Atelier installer used):
`CraftApp::mac_bundle_names`. When an update renames the bundle, the old copy goes to the Trash.
Its own self-update works the same way (`ArtCraft Launcher.app` → `Atelier Gate.app`).

The DMG window (`packaging/macos/dmg/`) is upstream's layout with the Gate mark on volcanic black
and ochre accents, regenerated for the `Atelier Gate` volume by `generate.py`.

Gate checks each download's SHA-256 and each bundle's id and version, but not a Developer ID
signature: the Atelier apps are unsigned until the Nation has one. Upstream pins its own team
(Learning Machines LLC), which the Atelier apps never carry; set `install::macos::TEAM_ID` to the
Nation's team id once releases are signed.

Each app's details page reads its pictures from upstream's `storytold/craft-launcher-assets` (they
show the apps' own windows); `details::SCREENSHOTS_BASE` would point at a Nation repository instead.

Still for the packaging pass: Windows and Linux installers, signing, the package scripts' messages
and maintainer, and the AppStream brand colours.
