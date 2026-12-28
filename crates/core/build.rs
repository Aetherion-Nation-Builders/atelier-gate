#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

//! Atelier Gate's catalog, compiled in: the twelve Atelier apps from `catalog.toml` and their icons
//! from `assets/app-icons/`, all in this repository. Upstream's build script downloads ArtCraft's
//! signed catalog and icons from getartcraft.com instead; Gate never asks it (see `docs/brand.md`).
//!
//! The generated files keep upstream's names and shapes, so the rest of the code merges unchanged:
//! `catalog.rs` (`SUITE`), `details.rs` (`DETAILS`), `app_icons.rs`, `app-icons/<id>.png` and
//! `installer-apps.txt` (the Windows installer art). `catalog.toml` and `catalog.toml.sig` in
//! `OUT_DIR` are upstream's signed catalog test fixture (`tests/fixtures/hosted-catalog.toml`),
//! which upstream's hosted-catalog tests read as `BUILD_CATALOG_TOML` / `BUILD_CATALOG_SIG`; Gate
//! never activates it (`hosted_catalog::ENABLED` is false).

use std::error::Error;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::{env, fs};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, VerifyingKey, pkcs8::DecodePublicKey};
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

const PUBLIC_KEY_PEM: &str = include_str!("assets/launcher-catalog-public-key.pem");
const FIXTURE: &str = "tests/fixtures/hosted-catalog.toml";
const FIXTURE_SIG: &str = "tests/fixtures/hosted-catalog.toml.sig";
const ICONS: &str = "../../assets/app-icons";
const MAX_ICON_BYTES: usize = 256 << 10;

#[derive(Deserialize)]
struct Manifest {
    apps: Vec<App>,
}

#[derive(Deserialize)]
struct App {
    id: String,
    name: String,
    /// Atelier Gate: the full product name (`Atelier Pigment`) and upstream's (`PhotoCraft`).
    product: String,
    upstream_name: String,
    tagline: String,
    color: [u8; 3],
    ink_light: [u8; 3],
    ink_dark: [u8; 3],
    repo: String,
    former_repo: Option<String>,
    #[serde(default)]
    former_ids: Vec<String>,
    #[serde(default)]
    former_names: Vec<String>,
    kind: String,
    publisher: String,
    msi_publisher: Option<String>,
    bundle: Option<String>,
    #[serde(default)]
    former_bundles: Vec<String>,
    site: Option<String>,
    mac_team: Option<String>,
    mac_bundle_name: Option<String>,
    icon_sha256: String,
    nightly_icon_url: Option<String>,
    nightly_icon_sha256: Option<String>,
    details: Option<Details>,
}

#[derive(Deserialize)]
struct Details {
    headline: String,
    about: String,
    platforms: String,
    #[serde(default)]
    features: Vec<Feature>,
    #[serde(default)]
    shots: Vec<Shot>,
}

#[derive(Deserialize)]
struct Feature {
    title: String,
    text: String,
}

#[derive(Deserialize)]
struct Shot {
    key: String,
    caption: String,
}

fn optional(s: &Option<String>) -> String {
    s.as_ref().map_or_else(|| "None".to_owned(), |v| format!("Some({v:?})"))
}

fn slice(items: &[String]) -> String {
    format!("&{items:?}")
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Upstream's fixture must still verify with upstream's pinned key, as its tests expect.
fn verify_fixture(bytes: &[u8], signature: &[u8]) -> Result<(), String> {
    let key = VerifyingKey::from_public_key_pem(PUBLIC_KEY_PEM).map_err(|e| format!("pinned key: {e}"))?;
    let encoded = std::str::from_utf8(signature).map_err(|_| "signature is not UTF-8")?.trim();
    let decoded = STANDARD.decode(encoded).map_err(|_| "invalid base64 signature")?;
    let sig = Signature::from_slice(&decoded).map_err(|_| "invalid Ed25519 signature length")?;
    key.verify_strict(bytes, &sig).map_err(|_| format!("{FIXTURE} does not match its signature and the pinned key"))
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=catalog.toml");
    println!("cargo:rerun-if-changed=assets/launcher-catalog-public-key.pem");
    println!("cargo:rerun-if-changed={FIXTURE}");
    println!("cargo:rerun-if-changed={FIXTURE_SIG}");
    println!("cargo:rerun-if-changed={ICONS}");

    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR missing")?);
    let manifest: Manifest = toml::from_str(&fs::read_to_string("catalog.toml")?)?;

    let fixture = fs::read(FIXTURE)?;
    let fixture_sig = fs::read(FIXTURE_SIG)?;
    verify_fixture(&fixture, &fixture_sig)?;
    fs::write(out.join("catalog.toml"), &fixture)?;
    fs::write(out.join("catalog.toml.sig"), &fixture_sig)?;

    let out_icons = out.join("app-icons");
    fs::create_dir_all(&out_icons)?;

    // The Windows installer art shows the official apps in catalog order.
    let installer_apps = manifest.apps.iter().filter(|app| app.kind == "official").map(|app| app.id.as_str()).collect::<Vec<_>>().join("\n");
    fs::write(out.join("installer-apps.txt"), installer_apps)?;

    let mut apps = format!("pub const SUITE: [CraftApp; {}] = [\n", manifest.apps.len());
    let count = manifest.apps.iter().filter(|a| a.details.is_some()).count();
    let mut details = format!("pub const DETAILS: [AppDetails; {count}] = [\n");
    let mut icons = String::from("fn bundled_app_icon_png(id: &str) -> Option<&'static [u8]> {\n    Some(match id {\n");

    for app in &manifest.apps {
        let kind = match app.kind.as_str() {
            "official" => "Official",
            "community" => "Community",
            _ => return Err(format!("unknown app kind for {}", app.id).into()),
        };
        let icon_file = format!("{}.png", app.id);
        let icon_bytes = fs::read(PathBuf::from(ICONS).join(&icon_file))?;
        if icon_bytes.len() > MAX_ICON_BYTES || !icon_bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err(format!("{ICONS}/{icon_file} is not a PNG of at most {MAX_ICON_BYTES} bytes").into());
        }
        if sha256_hex(&icon_bytes) != app.icon_sha256 {
            return Err(format!("{ICONS}/{icon_file} does not match icon_sha256 in catalog.toml").into());
        }
        fs::write(out_icons.join(&icon_file), &icon_bytes)?;
        writeln!(icons, "        {:?} => include_bytes!(concat!(env!(\"OUT_DIR\"), \"/app-icons/{icon_file}\")),", app.id)?;
        // Atelier Gate: no Nightly icons. Upstream downloads them from getartcraft.com at build
        // time (`nightly_icon_url`); Gate never asks it, and our catalog names none.
        if app.nightly_icon_url.is_some() || app.nightly_icon_sha256.is_some() {
            return Err(format!("catalog.toml: {} names a Nightly icon, which Gate does not fetch", app.id).into());
        }

        writeln!(
            apps,
            "CraftApp {{ id: {:?}, name: {:?}, product: {:?}, upstream_name: {:?}, tagline: {:?}, color: {:?}, ink_light: {:?}, ink_dark: {:?}, repo: {:?}, former_repo: {}, former_ids: {}, former_names: {}, kind: AppKind::{kind}, publisher: {:?}, msi_publisher: {}, bundle: {}, former_bundles: {}, site: {}, mac_team: {}, mac_bundle_name: {} }},",
            app.id,
            app.name,
            app.product,
            app.upstream_name,
            app.tagline,
            app.color,
            app.ink_light,
            app.ink_dark,
            app.repo,
            optional(&app.former_repo),
            slice(&app.former_ids),
            slice(&app.former_names),
            app.publisher,
            optional(&app.msi_publisher),
            optional(&app.bundle),
            slice(&app.former_bundles),
            optional(&app.site),
            optional(&app.mac_team),
            optional(&app.mac_bundle_name)
        )?;
        if let Some(d) = &app.details {
            write!(
                details,
                "AppDetails {{ id: {:?}, headline: {:?}, about: {:?}, platforms: {:?}, features: &[",
                app.id, d.headline, d.about, d.platforms
            )?;
            for f in &d.features {
                write!(details, "feature({:?}, {:?}),", f.title, f.text)?;
            }
            write!(details, "], shots: &[")?;
            for s in &d.shots {
                write!(details, "shot({:?}, {:?}),", s.key, s.caption)?;
            }
            writeln!(details, "] }},")?;
        }
    }
    apps.push_str("];\n");
    details.push_str("];\n");
    icons.push_str("        _ => return None,\n    })\n}\n\n");
    // Atelier Gate bundles no Nightly icons (see above): the app's own icon stands in.
    icons.push_str("fn bundled_nightly_icon_png(_id: &str) -> Option<&'static [u8]> {\n    None\n}\n");

    fs::write(out.join("catalog.rs"), apps)?;
    fs::write(out.join("details.rs"), details)?;
    fs::write(out.join("app_icons.rs"), icons)?;
    Ok(())
}
