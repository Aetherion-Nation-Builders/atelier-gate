# Pulling in upstream work

Upstream is [storytold/craft-launcher](https://github.com/storytold/craft-launcher) (ArtCraft
Launcher). We merge its `main` into ours; our changes stay a thin layer on top (`docs/brand.md`).

```bash
scripts/sync-upstream.sh            # fetch upstream, merge into a branch, run the checks
```

The script adds the `upstream` remote if it is missing, creates `sync/upstream-<date>` from
`main`, merges `upstream/main`, and leaves the checks to you (`cargo xtask ci`). Open a pull
request from that branch; `main` is protected and is only changed through pull requests.

Conflicts come from the files the brand layer touches. `NOTICE` keeps our version automatically
(`.gitattributes` marks it `merge=ours`; the script enables that merge driver). `README.md` is
our header on top of upstream's feature sections, so upstream README edits merge in below the
line; if the header conflicts, keep ours. For anything else, keep upstream's logic and re-apply
the rename. These need a look on every sync, because upstream changes them often:

- `crates/core/build.rs`: since the 2026-12 sync upstream's build script downloads ArtCraft's
  signed catalog and app icons from getartcraft.com and deleted `catalog.toml` and
  `assets/app-icons/`. Gate's build script reads our `catalog.toml` and icons instead and writes
  the same generated files; upstream's signed catalog stays only as a test fixture
  (`crates/core/tests/fixtures/hosted-catalog.toml`). Keep it that way.
- `crates/core/catalog.toml` (the app list and details pages, since upstream 0.19) and
  `crates/core/src/catalog.rs`: a new app upstream needs an Atelier app (name, repo, icon) before
  Gate lists it; keep our names, repos and links. Regenerate our 12 entries from upstream's file
  when its schema changes (keep `product`, `upstream_name`, `mac_bundle_name = "Atelier <App>"`,
  the Nation's repo and publisher, no `mac_team`). `hosted_catalog::ENABLED` stays `false`.
- `crates/ui-egui/src/i18n/*.tsv`: new rows that mention ArtCraft, Discord or the Craft App Suite.
- `assets/app-icons/`: keep ours (each Atelier app's own icon), never upstream's.
- Apps upstream adds that have no Atelier repo yet (FigCraft, added in 0.4.1; AniCraft and the
  community app MailCraft, added in the 2026-11-16 sync; TextureCraft, MaterialCraft, Craft
  Anything, ArtCraft, FontCraft, LoopCraft, StencilCraft and the community apps SolidCraft and
  NoteCraft, listed by upstream's hosted catalog) stay out of
  `SUITE`, `details::DETAILS`, `icons::app`, the install icons and the Windows wizard art until
  the Nation forks them.
- ArtCraft services Gate never contacts: the release feed and Nightly discovery (`feed::FEED_URL`
  `None`), the hosted catalog (`hosted_catalog::ENABLED`), the announcements file
  (`notices::ENABLED`), and the screenshots host on getartcraft.com (`details::SCREENSHOTS_BASE`
  is the GitHub pictures repository). The craft.ing Extensions page stays behind upstream's
  feature flag (off by default). `notify-services.yml` (it tells ArtCraft's services about a
  release) is removed here.
- Header logo: `crates/ui-egui/src/brand.rs` draws the Gate mark and the Atelier name; upstream's
  `assets/logo-parts/` (ArtCraft's marks) and `assets/nightly-icons/` (the storytold apps'
  Pre-Release icons) are not taken.
- Upstream moved its workflows to `storytold/craft-common-actions` (reusable workflows at `@main`).
  We keep our own `release.yml`, `packaging-lint.yml` and `windows-arm64.yml` rather than run
  another organization's workflows with our release secrets; `freebsd.yml` (off here) takes
  upstream's.

CI here is upstream's: `ci.yml` (tests, clippy and the wasm check) on every pull request, and
packaging lint on pull requests that touch packaging, workflows or the app icon. Turned off in
this repository, on purpose (they cost Actions minutes and build things we do not ship yet):
`freebsd.yml` and `windows-arm64.yml`. Turn one on from the Actions tab when it is wanted.
`release.yml` builds the macOS DMG only for now (`docs/brand.md` › Releases); when syncing, keep
our lines in it and in `packaging/macos/package.sh` and `verify.sh`.
