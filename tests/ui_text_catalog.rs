//! The text catalog has to stay honest.
//!
//! `ui_text.json` is the project's single source for player-facing English, and
//! it had drifted to 110 dead keys out of 366 — nearly a third. A key nothing
//! reads is worse than no key: an author edits the wording, sees no change, and
//! has no way to tell whether the screen was rewritten in hardcoded English or
//! they simply typed the wrong name.

use std::fs;
use std::path::{Path, PathBuf};

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn collect_rust_sources(dir: &Path, skip_file_name: &str, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rust_sources(&path, skip_file_name, out);
        } else if path.extension().is_some_and(|ext| ext == "rs")
            && path.file_name().is_some_and(|name| name != skip_file_name)
        {
            if let Ok(text) = fs::read_to_string(&path) {
                out.push(text);
            }
        }
    }
}

/// Field names declared on the catalog's structs, in declaration order.
fn declared_fields(catalog_source: &str) -> Vec<String> {
    catalog_source
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim_start();
            let rest = trimmed.strip_prefix("pub ")?;
            let name = rest.split(':').next()?.trim();
            if name.is_empty()
                || name == "version"
                || !name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit())
            {
                return None;
            }
            Some(name.to_owned())
        })
        .collect()
}

#[test]
fn every_text_key_is_read_by_a_screen() {
    let root = manifest_dir();
    let catalog_path = root.join("src/data/ui_text.rs");
    let catalog_source = fs::read_to_string(&catalog_path).expect("ui_text.rs should be readable");

    let mut sources = Vec::new();
    collect_rust_sources(&root.join("src"), "ui_text.rs", &mut sources);
    let all_source = sources.join("\n");

    // A field is "read" if it is accessed as `.name` anywhere outside the
    // catalog's own declaration. Shared names across sub-structs are counted
    // conservatively — the point is to catch whole keys nothing touches, not to
    // prove which struct a given access belongs to.
    let unread = declared_fields(&catalog_source)
        .into_iter()
        .filter(|name| !all_source.contains(&format!(".{name}")))
        .collect::<Vec<_>>();

    assert!(
        unread.is_empty(),
        "{} text key(s) in ui_text.rs are never read by any screen — wire them up or delete them: {unread:?}",
        unread.len()
    );
}

fn string_literals_without_comments(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut literals = Vec::new();
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'/' && bytes.get(index + 1) == Some(&b'/') {
            index += 2;
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }
        if bytes[index] == b'/' && bytes.get(index + 1) == Some(&b'*') {
            index += 2;
            while index + 1 < bytes.len() && !(bytes[index] == b'*' && bytes[index + 1] == b'/') {
                index += 1;
            }
            index = (index + 2).min(bytes.len());
            continue;
        }
        if bytes[index] != b'"' {
            index += 1;
            continue;
        }

        let start = index + 1;
        index += 1;
        let mut escaped = false;
        while index < bytes.len() {
            let byte = bytes[index];
            if byte == b'"' && !escaped {
                literals.push(source[start..index].to_owned());
                index += 1;
                break;
            }
            escaped = byte == b'\\' && !escaped;
            if byte != b'\\' {
                escaped = false;
            }
            index += 1;
        }
    }

    literals
}

fn looks_like_catalogue_bypass(literal: &str) -> bool {
    let literal = literal.trim();
    if literal.is_empty() || literal.contains('{') || literal.contains('}') {
        return false;
    }
    if !literal
        .chars()
        .any(|character| character.is_ascii_alphabetic())
    {
        return false;
    }

    // Screen implementation strings are normally ids (`core`, `projects`),
    // format fragments, or punctuation. A readable phrase or an upper-case
    // one-word label is player-facing copy and must come from `ui_text.json`.
    literal.chars().any(char::is_whitespace)
        || literal
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_uppercase())
}

#[test]
fn audited_sources_do_not_add_player_facing_literals() {
    let root = manifest_dir();
    let source_paths = [
        "src/game/actions.rs",
        "src/game/actions/campaign.rs",
        "src/game/navigation.rs",
        "src/game/settings.rs",
        "src/ui/screens/campaign_ending.rs",
        "src/ui/screens/contract_desk.rs",
        "src/ui/screens/contract_desk_sections.rs",
        "src/ui/screens/contract_desk_candidates.rs",
        "src/ui/screens/expedition_planning.rs",
        "src/ui/screens/expedition_planning_layout.rs",
        "src/ui/screens/expedition_planning_team.rs",
        "src/ui/screens/expedition_planning_view.rs",
        "src/ui/screens/expedition_planning_sections.rs",
        "src/ui/screens/town_management.rs",
        "src/ui/screens/town_overview_sections.rs",
        "src/ui/screens/town_overview_panels.rs",
        "src/ui/screens/monster_profile.rs",
        "src/ui/screens/monster_profile_stats.rs",
        "src/ui/screens/hatch_reveal.rs",
        "src/ui/screens/hatchery_management_sections.rs",
        "src/ui/screens/hatchery_management_detail.rs",
        "src/ui/screens/hatchery_replacement.rs",
        "src/ui/screens/guild_hall_management_sections.rs",
        "src/ui/screens/guild_hall_worker_cards.rs",
        "src/ui/mobile.rs",
        "src/ui/mobile_intro.rs",
        "src/ui/view_models.rs",
    ];
    let mut bypasses = Vec::new();

    for relative_path in source_paths {
        let path = root.join(relative_path);
        let source = fs::read_to_string(&path).expect("audited UI screen should be readable");
        for literal in string_literals_without_comments(&source) {
            // This is an invariant used only to explain an impossible internal
            // state; it is not shown to players and cannot be catalogued.
            if literal == "game data" {
                continue;
            }
            if looks_like_catalogue_bypass(&literal) {
                bypasses.push(format!("{relative_path}: {literal:?}"));
            }
        }
    }

    assert!(
        bypasses.is_empty(),
        "player-facing literals bypass ui_text.json: {bypasses:?}"
    );
}
