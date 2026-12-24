//! The card store as a whole: its shards (`crates/cards/sets/<code>/`, one
//! crate per home set), creating one, and the manifests' lists of them,
//! between `# shards: begin` and `# shards: end` lines, kept by [`sync`]:
//! the aggregator's (`crates/cards/Cargo.toml`: a dependency, a
//! `set-<code>` feature and its place in `default` per shard) and the
//! workspace's (the root `Cargo.toml`: each shard's release profile).

use crate::shard::{self, Data};
use crate::{sorted_entries, write};
use std::collections::BTreeSet;
use std::path::Path;

/// The codes of the shards (the directories of `crates/cards/sets/`).
pub fn shards(root: &Path) -> Vec<String> {
    sorted_entries(&root.join("crates/cards/sets"))
        .into_iter()
        .filter(|p| p.is_dir())
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

const BEGIN: &str = "# shards: begin";
const END: &str = "# shards: end";

/// The aggregator manifest's three lists of shards, in the order they
/// appear: `default`'s features, the features, the dependencies.
const LINES: [fn(&str) -> String; 3] = [
    |c| format!("    \"set-{c}\","),
    |c| format!("set-{c} = [\"dep:mtg-engine-cards-{c}\"]"),
    |c| format!("mtg-engine-cards-{c} = {{ path = \"sets/{c}\", optional = true }}"),
];

/// The workspace manifest's list of shards: each one's release profile.
const PROFILE_LINES: [fn(&str) -> String; 1] =
    [|c| format!("mtg-engine-cards-{c} = {{ opt-level = 0 }}")];

/// The shard codes in each of the aggregator manifest's three lists.
pub fn listed(manifest: &str) -> Vec<BTreeSet<String>> {
    let mut lists = vec![];
    let mut inside: Option<BTreeSet<String>> = None;
    for line in manifest.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(BEGIN) {
            inside = Some(BTreeSet::new());
        } else if trimmed.starts_with(END) {
            lists.extend(inside.take());
        } else if let Some(list) = inside.as_mut() {
            let code = trimmed
                .trim_start_matches('"')
                .trim_start_matches("set-")
                .trim_start_matches("mtg-engine-cards-");
            let end = code
                .find(|c: char| !c.is_ascii_alphanumeric())
                .unwrap_or(code.len());
            if end > 0 {
                list.insert(code[..end].to_string());
            }
        }
    }
    lists
}

/// Rewrites the manifests' lists of shards (the aggregator's and the
/// workspace's) to the shards there are (`crates/cards/sets/`), in code
/// order.
pub fn sync(root: &Path) {
    let codes = shards(root);
    sync_lists(&root.join("crates/cards/Cargo.toml"), &codes, &LINES);
    sync_lists(&root.join("Cargo.toml"), &codes, &PROFILE_LINES);
}

/// Rewrites the lists of shards in the manifest at `path`, one per entry
/// of `lines`, in order.
fn sync_lists(path: &Path, codes: &[String], lines: &[fn(&str) -> String]) {
    let text = std::fs::read_to_string(path).unwrap();
    let mut out = String::new();
    let mut region = 0;
    let mut skipping = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(BEGIN) {
            out.push_str(line);
            out.push('\n');
            let render = lines.get(region).unwrap_or_else(|| {
                panic!(
                    "{}: more than {} `{BEGIN}` lists",
                    path.display(),
                    lines.len()
                )
            });
            for code in codes {
                out.push_str(&render(code));
                out.push('\n');
            }
            region += 1;
            skipping = true;
        } else if trimmed.starts_with(END) {
            skipping = false;
            out.push_str(line);
            out.push('\n');
        } else if !skipping {
            out.push_str(line);
            out.push('\n');
        }
    }
    if region != lines.len() {
        panic!(
            "{}: expected {} `{BEGIN}` lists",
            path.display(),
            lines.len()
        );
    }
    write(path, &out);
}

/// Creates the shard of set `code` (if it doesn't exist): its manifest,
/// build script and `src/lib.rs` (`src/defs/` comes with its first card:
/// git keeps no empty directory, and an empty one left by a checkout
/// would be a workspace member without a manifest); then lists it in the
/// aggregator's manifest. Returns whether it was new.
pub fn create_shard(data: &mut Data, code: &str) -> bool {
    let root = data.root().to_path_buf();
    let dir = shard::dir(&root, code);
    let new = !dir.join("Cargo.toml").exists();
    if new {
        let name = data
            .set_name(code)
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        write(
            &dir.join("Cargo.toml"),
            &format!(
                "[package]\n\
                 name = \"mtg-engine-cards-{code}\"\n\
                 description = \"The card store's cards whose home set is {name} ({code})\"\n\
                 version.workspace = true\n\
                 edition.workspace = true\n\
                 license.workspace = true\n\
                 publish = false\n\
                 \n\
                 [lib]\n\
                 # Tested through the workspace's `tests/` (the card suite).\n\
                 test = false\n\
                 doctest = false\n\
                 \n\
                 [dependencies]\n\
                 mtg-engine-core.workspace = true\n\
                 mtg-engine-card-helpers.workspace = true\n\
                 \n\
                 [build-dependencies]\n\
                 mtg-engine-card-build.workspace = true\n"
            ),
        );
        write(
            &dir.join("build.rs"),
            "//! Writes `src/lib.rs` from the card files in `src/defs/`\n\
             //! (`mtg_engine_card_build::shard`).\n\
             \n\
             fn main() {\n    mtg_engine_card_build::shard::build();\n}\n",
        );
        shard::generate(&dir, data, std::time::SystemTime::now());
    }
    sync(&root);
    new
}
