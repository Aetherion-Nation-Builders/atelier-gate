//! Atelier Gate: three of upstream's apps as plain values, for upstream's tests of community and
//! official-app behaviour that Gate keeps (repo renames, bundle ids, Nightly policy). They are not
//! in [`crate::catalog::SUITE`] and [`crate::CraftApp::by_id`] never finds them: Gate lists only
//! the Atelier apps. Values from upstream's signed catalog fixture
//! (`tests/fixtures/hosted-catalog.toml`).

use crate::catalog::{ARTCRAFT_TEAM_ID, AppKind, CraftApp};

/// Upstream's community CAD app.
pub const SOLIDCRAFT: CraftApp = CraftApp {
    id: "solidcraft",
    name: "SolidCraft",
    product: "SolidCraft",
    upstream_name: "SolidCraft",
    tagline: "Parametric 3D CAD",
    color: [70, 161, 251],
    ink_light: [22, 83, 174],
    ink_dark: [140, 196, 255],
    repo: "tangency-labs/solidcraft",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    kind: AppKind::Community,
    publisher: "Tangency Labs",
    msi_publisher: Some("SolidCraft contributors"),
    bundle: Some("io.tangencylabs.solidcraft"),
    former_bundles: &["ai.storyteller.solidcraft", "ai.storyteller.solvecraft"],
    site: Some("https://solidcraft.io"),
    mac_team: Some("G5QA5U5X2S"),
    mac_bundle_name: Some("SolidCraft"),
};

/// Upstream's community mail app, which moved from `UCS-Care-Group` to `UCSLabs`.
pub const MAILCRAFT: CraftApp = CraftApp {
    id: "mailcraft",
    name: "MailCraft",
    product: "MailCraft",
    upstream_name: "MailCraft",
    tagline: "Mail, calendar and contacts",
    color: [15, 104, 240],
    ink_light: [6, 52, 196],
    ink_dark: [143, 191, 255],
    repo: "UCSLabs/mailcraft",
    former_repo: Some("UCS-Care-Group/mailcraft"),
    former_ids: &[],
    former_names: &[],
    kind: AppKind::Community,
    publisher: "UCS Labs",
    msi_publisher: Some("MailCraft contributors"),
    bundle: Some("io.github.billsecond.mailcraft"),
    former_bundles: &[],
    site: Some("https://mailcraft.work"),
    mac_team: None,
    mac_bundle_name: Some("MailCraft"),
};

/// Upstream's official app with a hyphen in its id.
pub const CRAFT_ANYTHING: CraftApp = CraftApp {
    id: "craft-anything",
    name: "Craft Anything",
    product: "Craft Anything",
    upstream_name: "Craft Anything",
    tagline: "Find out how any software works, then craft your own",
    color: [78, 123, 251],
    ink_light: [22, 89, 196],
    ink_dark: [116, 170, 255],
    repo: "storytold/craft-anything",
    former_repo: None,
    former_ids: &[],
    former_names: &[],
    kind: AppKind::Official,
    publisher: "ArtCraft",
    msi_publisher: Some("Learning Machines LLC"),
    bundle: None,
    former_bundles: &[],
    site: Some("https://getartcraft.com/apps/craft-anything"),
    mac_team: Some(ARTCRAFT_TEAM_ID),
    mac_bundle_name: Some("Craft Anything"),
};

/// An app by id: Gate's own catalog first, then the three upstream apps above.
pub fn any(id: &str) -> Option<&'static CraftApp> {
    CraftApp::by_id(id).or(match id {
        "solidcraft" => Some(&SOLIDCRAFT),
        "mailcraft" => Some(&MAILCRAFT),
        "craft-anything" => Some(&CRAFT_ANYTHING),
        _ => None,
    })
}
