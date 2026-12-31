//! Every implemented card must agree with Scryfall's data for its oracle id
//! (`data/sets/*.json`): same name, mana cost, types and power/toughness.
//! Every token definition likewise agrees with `data/tokens/*.json`.
//! This catches typos in hand-written definitions. The sets' manifests
//! (generated from the data, the card store and the blocked and excluded
//! lists) list every printing in the data, with the status the registry
//! agrees with.

use mtg_engine::cards;

use mtg_engine::{CardType, DoubleFacedKind, Scenario, SplitHalf, Supertype, queries};

use crate::common::*;
use std::collections::BTreeMap;

/// Every card data file, `data/sets/<set>.json`.
fn set_files() -> Vec<std::path::PathBuf> {
    std::fs::read_dir("data/sets")
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .collect()
}

/// Rules 702.160a / 719.2: an implemented card has a prototype exactly when
/// its data has the keyword, with the mana cost, power and toughness its
/// Oracle text's "Prototype {cost} — P/T" line gives.
#[test]
fn prototype_cards_match_their_prototype_line() {
    let cards: Vec<serde_json::Value> = set_files()
        .iter()
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).unwrap();
            serde_json::from_str::<Vec<serde_json::Value>>(&text).unwrap()
        })
        .collect();
    let by_id: BTreeMap<&str, &serde_json::Value> = cards
        .iter()
        .map(|c| (c["oracle_id"].as_str().unwrap(), c))
        .collect();
    let mut checked = 0;
    for (id, name) in &cards::implemented() {
        let def = cards::card(id).unwrap();
        let Some(data) = by_id.get(id.as_str()) else {
            continue;
        };
        let has_keyword = data["keywords"]
            .as_array()
            .is_some_and(|k| k.iter().any(|k| k == "Prototype"));
        assert_eq!(def.prototype.is_some(), has_keyword, "{name}: prototype");
        let Some(p) = def.prototype.as_deref() else {
            continue;
        };
        let line = data["oracle_text"]
            .as_str()
            .unwrap()
            .lines()
            .find(|l| l.starts_with("Prototype "))
            .unwrap_or_else(|| panic!("{name}: no prototype line"));
        let line = line.split(" (").next().unwrap();
        assert_eq!(
            line,
            format!("Prototype {} — {}/{}", p.mana_cost, p.power, p.toughness),
            "{name}: prototype values"
        );
        assert!(!def.is_prototyped, "{name}: the card isn't prototyped");
        checked += 1;
    }
    assert!(checked > 0, "no prototype card checked");
}

#[test]
fn implemented_cards_match_scryfall_data() {
    let files = set_files();
    let cards: Vec<serde_json::Value> = files
        .iter()
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).unwrap();
            serde_json::from_str::<Vec<serde_json::Value>>(&text).unwrap()
        })
        .collect();
    let by_id: BTreeMap<&str, &serde_json::Value> = cards
        .iter()
        .map(|c| (c["oracle_id"].as_str().unwrap(), c))
        .collect();

    for (id, name) in &cards::implemented() {
        let def = cards::card(id).unwrap();
        assert!(
            !cards::printings_of(id).is_empty(),
            "{name}: in no set's manifest"
        );
        let data = by_id
            .get(id.as_str())
            .unwrap_or_else(|| panic!("{name}: oracle id {id} is not in data/"));
        // Rules 723.2 / 723.4: a preparation card is its first face; the
        // second is its prepare spell.
        if data["layout"] == "prepare" {
            let faces = data["card_faces"].as_array().unwrap();
            check_face(&def, &faces[0], name);
            let spell = def
                .prepare_spell
                .as_deref()
                .unwrap_or_else(|| panic!("{name}: no prepare spell"));
            assert!(spell.is_prepare_spell, "{name}: prepare spell not marked");
            assert_eq!(
                spell.oracle_id.as_ref(),
                Some(id),
                "{name}: prepare spell id"
            );
            check_face(spell, &faces[1], &format!("{name}'s prepare spell"));
            continue;
        }
        assert!(
            def.prepare_spell.is_none(),
            "{name}: not a preparation card"
        );
        // Rules 709.1 / 709.4: a split card (in Scryfall's "split" layout)
        // has both names ("A // B"), the whole card's colors and both
        // halves' types; each half its own name, mana cost, type line and
        // rules text (a Room's halves share theirs, 709.5a).
        if data["layout"] == "split" {
            let faces = data["card_faces"].as_array().unwrap();
            let split = def
                .split
                .as_deref()
                .unwrap_or_else(|| panic!("{name}: not a split card"));
            assert_eq!(
                data["name"].as_str().unwrap(),
                def.name,
                "{name}: the card's name"
            );
            assert!(split.cast.is_none(), "{name}: marked as cast");
            for (half, face, which) in [
                (&split.left, &faces[0], "left"),
                (&split.right, &faces[1], "right"),
            ] {
                let label = format!("{name}'s {which} half");
                assert_eq!(half.oracle_id.as_ref(), Some(id), "{label}: id");
                assert!(half.split.is_none(), "{label}: split itself");
                check_face(half, face, &label);
                for ty in &half.types {
                    assert!(
                        def.types.contains(ty),
                        "{label}: the card has its type {ty:?}"
                    );
                }
                for sub in &half.subtypes {
                    assert!(
                        def.subtypes.contains(sub),
                        "{label}: the card has its subtype {sub}"
                    );
                }
            }
            for ty in &def.types {
                assert!(
                    split.left.types.contains(ty) || split.right.types.contains(ty),
                    "{name}: type {ty:?} on neither half"
                );
            }
            assert_eq!(
                def,
                def.with_halves(&SplitHalf::BOTH),
                "{name}: both halves combined"
            );
            let mut colors: Vec<String> =
                def.colors.iter().map(|c| c.symbol().to_string()).collect();
            let mut printed: Vec<String> = data["colors"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c.as_str().unwrap().to_string())
                .collect();
            colors.sort();
            printed.sort();
            assert_eq!(colors, printed, "{name}: colors");
            continue;
        }
        assert!(def.split.is_none(), "{name}: not a split card");
        // Rules 712.2 / 712.3 / 712.6: a double-faced card is its front
        // face, carrying its back face; each face has its own
        // characteristics, colors included (712.6d: a transforming card's
        // back face has no mana cost, and its color indicator gives its
        // colors).
        let kind = match data["layout"].as_str() {
            Some("modal_dfc") => Some(DoubleFacedKind::Modal),
            Some("transform") => Some(DoubleFacedKind::Transforming),
            _ => None,
        };
        if let Some(kind) = kind {
            let faces = data["card_faces"].as_array().unwrap();
            let dfc = def
                .double_faced
                .as_deref()
                .unwrap_or_else(|| panic!("{name}: not double-faced"));
            assert_eq!(dfc.kind, kind, "{name}: kind of double-faced card");
            assert!(!dfc.back, "{name}: defined by its back face");
            let back = &dfc.other_face;
            assert_eq!(back.oracle_id.as_ref(), Some(id), "{name}: back face id");
            for (face, data, which) in [(&def, &faces[0], "front"), (back, &faces[1], "back")] {
                let label = format!("{name}'s {which} face");
                check_face(face, data, &label);
                let mut colors: Vec<String> =
                    face.colors.iter().map(|c| c.symbol().to_string()).collect();
                let mut printed: Vec<String> = data["colors"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|c| c.as_str().unwrap().to_string())
                    .collect();
                colors.sort();
                printed.sort();
                assert_eq!(colors, printed, "{label}: colors");
                let loyalty = data["loyalty"].as_str().and_then(|l| l.parse::<u32>().ok());
                assert_eq!(face.loyalty, loyalty, "{label}: loyalty");
                // Rule 310.4a: a battle's printed defense.
                let defense = data["defense"].as_str().and_then(|d| d.parse::<u32>().ok());
                assert_eq!(face.defense, defense, "{label}: defense");
            }
            continue;
        }
        assert!(!def.is_double_faced(), "{name}: not double-faced");
        // Rules 716.2 / 716.4 / 721.2 / 721.4: an adventurer or omen card
        // (Scryfall's "adventure" layout) is its first face; the second is
        // its Adventure or Omen, an instant or sorcery with its own colors
        // (202.2, from its mana cost).
        if data["layout"] == "adventure" {
            let faces = data["card_faces"].as_array().unwrap();
            check_face(&def, &faces[0], name);
            let adventure = def
                .inset_spell
                .as_deref()
                .unwrap_or_else(|| panic!("{name}: no Adventure or Omen"));
            let what = format!("{name}'s inset spell");
            assert!(adventure.is_inset_spell, "{what}: not marked");
            assert!(!def.is_inset_spell, "{name}: the card itself is marked");
            let omen = faces[1]["type_line"]
                .as_str()
                .is_some_and(|t| t.contains("Omen"));
            assert_eq!(adventure.is_omen(), omen, "{what}: Omen");
            assert_eq!(adventure.is_adventure(), !omen, "{what}: Adventure");
            assert_eq!(adventure.oracle_id.as_ref(), Some(id), "{what}: id");
            assert!(
                adventure.inset_spell.is_none(),
                "{what}: has an inset spell"
            );
            check_face(adventure, &faces[1], &what);
            let face_colors = |d: &mtg_engine::CardDefinition| {
                let mut c: Vec<_> = d.colors.iter().map(|c| c.symbol().to_string()).collect();
                c.sort();
                c
            };
            let cost_colors = |face: &serde_json::Value| {
                let cost = face["mana_cost"].as_str().unwrap_or("");
                let mut c: Vec<String> = ["W", "U", "B", "R", "G"]
                    .into_iter()
                    .filter(|c| cost.contains(c))
                    .map(String::from)
                    .collect();
                c.sort();
                c
            };
            assert_eq!(face_colors(&def), cost_colors(&faces[0]), "{name}: colors");
            assert_eq!(
                face_colors(adventure),
                cost_colors(&faces[1]),
                "{what}: colors"
            );
            continue;
        }
        assert!(
            def.inset_spell.is_none(),
            "{name}: not an adventurer or omen card"
        );
        // Rules 710.1a-c: a flip card is its top half, carrying its bottom
        // half, which has the card's mana cost and color (the data gives
        // the cost on the top half only).
        if data["layout"] == "flip" {
            let halves = data["card_faces"].as_array().unwrap();
            assert!(!def.is_bottom_half(), "{name}: defined by its bottom half");
            check_face(&def, &halves[0], name);
            let bottom = def
                .bottom_half()
                .unwrap_or_else(|| panic!("{name}: no bottom half"));
            let what = format!("{name}'s bottom half");
            assert_eq!(bottom.oracle_id.as_ref(), Some(id), "{what}: id");
            let mut half = halves[1].clone();
            half["mana_cost"] = halves[0]["mana_cost"].clone();
            check_face(bottom, &half, &what);
            let printed: Vec<&str> = data["colors"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|c| c.as_str())
                .collect();
            for half in [&def, bottom] {
                let colors: Vec<String> =
                    half.colors.iter().map(|c| c.symbol().to_string()).collect();
                assert_eq!(colors, printed, "{name}: colors of {}", half.name);
            }
            continue;
        }
        assert!(def.flip.is_none(), "{name}: not a flip card");
        check_face(&def, data, name);
        // Rules 202.2 / 204.2: colors come from the mana cost and any color
        // indicator.
        let mut colors: Vec<String> = def.colors.iter().map(|c| c.symbol().to_string()).collect();
        let mut printed_colors: Vec<String> = data["colors"]
            .as_array()
            .map(|a| a.iter().map(|c| c.as_str().unwrap().to_string()).collect())
            .unwrap_or_default();
        colors.sort();
        printed_colors.sort();
        if data["card_faces"].is_null() {
            assert_eq!(colors, printed_colors, "{name}: colors");
        }
    }
}

/// The picture a client shows of a card (`cards::display_json`) has the name
/// everything else calls it by, in English, when some printing in the data
/// does, whatever name a drop or a crossover prints on others.
#[test]
fn shown_cards_have_their_own_names_on_them() {
    let shown: serde_json::Value = serde_json::from_str(cards::display_json()).unwrap();
    let mut own: std::collections::HashMap<String, bool> = Default::default();
    let mut has_own: std::collections::HashSet<String> = Default::default();
    for entry in std::fs::read_dir("data/sets").unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for c in serde_json::from_str::<Vec<serde_json::Value>>(&text).unwrap() {
            let mut names = vec![&c];
            names.extend(c["card_faces"].as_array().into_iter().flatten());
            let is_own = c["lang"] == "en"
                && names.iter().all(|f| {
                    [&f["printed_name"], &f["flavor_name"]]
                        .into_iter()
                        .all(|n| n.is_null() || *n == f["name"])
                });
            own.insert(c["id"].as_str().unwrap().to_string(), is_own);
            if is_own {
                has_own.insert(c["oracle_id"].as_str().unwrap().to_string());
            }
        }
    }
    let wrong: Vec<&str> = shown["cards"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(id, card)| has_own.contains(*id) && !own[card["scryfall"].as_str().unwrap()])
        .map(|(_, card)| card["name"].as_str().unwrap())
        .collect();
    assert!(wrong.is_empty(), "shown under another name: {wrong:?}");
    let baldin = &shown["cards"]["14493624-fdc7-4630-9b1e-f35668651108"];
    assert_eq!(baldin["sets"][0], "tdc", "Baldin, Century Herdmaster");
}

/// What clients show of a token (`cards::display_json`) has the name the
/// engine gives it, each face's of a double-faced one (rules 111.4, 111.10i).
#[test]
fn shown_tokens_have_the_engines_names() {
    let shown: serde_json::Value = serde_json::from_str(cards::display_json()).unwrap();
    for def in cards::tokens::all().iter().filter(|t| t.is_token) {
        let token = &shown["tokens"][def.oracle_id.as_ref().unwrap().as_str()];
        let name = match def.back_face_definition() {
            Some(back) => format!("{} // {}", def.name, back.name),
            None => def.name.clone(),
        };
        assert_eq!(token["name"].as_str(), Some(name.as_str()));
        for (face, def) in token["faces"]
            .as_array()
            .into_iter()
            .flatten()
            .zip([Some(def), def.back_face_definition()])
        {
            assert_eq!(face["name"].as_str(), Some(def.unwrap().name.as_str()));
        }
    }
}

/// Every token definition (`cards::tokens`) agrees with Scryfall's data for
/// its token oracle id (`data/tokens/*.json`): name, types, subtypes,
/// colors, power/toughness, loyalty and keywords, and each triggered and
/// activated (non-mana) ability carries text from the token's oracle text.
/// The tokens rules code makes (`mtg_engine_core` can't name
/// `cards::token_ids`, which is generated in the cards crate) are the
/// defined tokens of those ids.
#[test]
fn rules_code_token_ids_are_defined_tokens() {
    use mtg_engine::mechanics::{
        afterlife, amass, dungeon, empower, endure, fabricate, gift, incubate, investigate,
        job_select, mobilize, recruit,
    };
    for (id, constant) in [
        (investigate::CLUE, cards::token_ids::CLUE),
        (fabricate::SERVO, cards::token_ids::SERVO),
        (job_select::HERO, cards::token_ids::HERO_1_1_COLORLESS),
        (empower::JACE, cards::token_ids::JACE),
        (afterlife::SPIRIT, cards::token_ids::SPIRIT_1_1_WHITE_BLACK),
        (amass::GOBLIN_ARMY, cards::token_ids::GOBLIN_ARMY),
        (amass::ORC_ARMY, cards::token_ids::ORC_ARMY),
        (amass::ZOMBIE_ARMY, cards::token_ids::ZOMBIE_ARMY),
        (amass::SLIVER_ARMY, cards::token_ids::SLIVER_ARMY),
        (
            dungeon::DUNGEON_OF_THE_MAD_MAGE,
            cards::token_ids::DUNGEON_OF_THE_MAD_MAGE,
        ),
        (
            dungeon::LOST_MINE_OF_PHANDELVER,
            cards::token_ids::LOST_MINE_OF_PHANDELVER,
        ),
        (
            dungeon::TOMB_OF_ANNIHILATION,
            cards::token_ids::TOMB_OF_ANNIHILATION,
        ),
        (
            recruit::HUMAN_SOLDIER,
            cards::token_ids::HUMAN_SOLDIER_1_1_WHITE,
        ),
        (gift::FOOD, cards::token_ids::FOOD),
        (gift::TREASURE, cards::token_ids::TREASURE),
        (gift::FISH, cards::token_ids::FISH_1_1_BLUE),
        (gift::OCTOPUS, cards::token_ids::OCTOPUS),
        (mobilize::WARRIOR, cards::token_ids::WARRIOR_1_1_RED),
        (endure::SPIRIT, cards::token_ids::SPIRIT_X_X_WHITE),
        (incubate::INCUBATOR, cards::token_ids::INCUBATOR_PHYREXIAN),
    ] {
        assert_eq!(id, constant);
        assert!(cards::token(&id).is_some(), "{id} is a defined token");
    }
}

#[test]
fn token_definitions_match_scryfall_data() {
    let tokens: Vec<serde_json::Value> = std::fs::read_dir("data/tokens")
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).unwrap();
            serde_json::from_str::<Vec<serde_json::Value>>(&text).unwrap()
        })
        .collect();
    let by_id: BTreeMap<&str, &serde_json::Value> = tokens
        .iter()
        .map(|c| (c["oracle_id"].as_str().unwrap(), c))
        .collect();
    let all = cards::tokens::all();
    assert!(!all.is_empty());
    for def in &all {
        let name = format!("token {}", def.name);
        let id = def
            .oracle_id
            .as_ref()
            .expect("a token definition has its oracle id");
        let data = by_id
            .get(id.as_str())
            .unwrap_or_else(|| panic!("{name}: oracle id {id} is not in data/tokens"));
        // Rule 309.2: a dungeon card is a card from outside the game, not a
        // token.
        assert!(
            def.is_token || def.has_type(CardType::Dungeon),
            "{name}: not a token"
        );
        assert_eq!(def.printing, None, "{name}: a definition has no printing");
        // A double-faced token (rule 111.10i): each face against its own
        // data, both faces the one token.
        let faces: Vec<(&mtg_engine::CardDefinition, &serde_json::Value)> =
            match data["card_faces"].as_array() {
                // Undercity's other side, The Initiative, reminds of rule
                // 727: it isn't a face of the dungeon.
                Some(printed) if def.has_type(CardType::Dungeon) => vec![(def, &printed[0])],
                Some(printed) => {
                    let back = def
                        .back_face_definition()
                        .unwrap_or_else(|| panic!("{name}: a double-faced token has a back face"));
                    assert_eq!(printed.len(), 2, "{name}: two faces");
                    assert!(back.is_token, "{name}: its back face is a token");
                    assert_eq!(back.oracle_id, def.oracle_id, "{name}: one token");
                    vec![(def, &printed[0]), (back, &printed[1])]
                }
                None => {
                    assert!(!def.is_double_faced(), "{name}: not double-faced");
                    vec![(def, *data)]
                }
            };
        let keywords: Vec<String> = data["keywords"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|k| k.as_str().unwrap().to_lowercase())
                    .collect()
            })
            .unwrap_or_default();
        for (def, data) in faces {
            check_face(def, data, &name);
            let mut colors: Vec<String> =
                def.colors.iter().map(|c| c.symbol().to_string()).collect();
            let mut printed: Vec<String> = data["colors"]
                .as_array()
                .map(|a| a.iter().map(|c| c.as_str().unwrap().to_string()).collect())
                .unwrap_or_default();
            colors.sort();
            printed.sort();
            assert_eq!(colors, printed, "{name}: colors");
            let loyalty = data["loyalty"].as_str().and_then(|s| s.parse::<u32>().ok());
            assert_eq!(def.loyalty, loyalty, "{name}: loyalty");
            let defense = data["defense"].as_str().and_then(|s| s.parse::<u32>().ok());
            assert_eq!(def.defense, defense, "{name}: defense");
            let oracle = data["oracle_text"].as_str().unwrap_or("").to_lowercase();
            for (i, ability) in def.abilities.iter().enumerate() {
                let text = match ability {
                    mtg_engine::Ability::Keyword(k) => {
                        let k = format!("{k:?}").to_lowercase();
                        assert!(
                            // "Start your engines!" is `StartYourEngines`.
                            keywords
                                .iter()
                                .any(|w| w.replace(' ', "").trim_end_matches('!') == k),
                            "{name}: keyword {k} isn't in its data"
                        );
                        continue;
                    }
                    mtg_engine::Ability::Triggered(t) => &t.text,
                    mtg_engine::Ability::Activated(a) if !a.mana_ability => &a.text,
                    _ => continue,
                };
                let text = text
                    .as_deref()
                    .unwrap_or_else(|| panic!("{name}: ability {i} has no oracle text"));
                // Rule 207.2: a keyword's reminder text, which the token's
                // oracle text may leave out, isn't part of the ability.
                let text = text.to_lowercase();
                let rules_text = text.split(" (").next().unwrap_or(&text);
                assert!(
                    oracle.contains(&text) || oracle.contains(rules_text),
                    "{name}: ability {i}'s text isn't in its oracle text: {text:?}"
                );
            }
        }
    }
    // One definition per token.
    let ids: std::collections::BTreeSet<_> = all.iter().map(|d| &d.oracle_id).collect();
    assert_eq!(ids.len(), all.len(), "a token is defined twice");
}

/// One face of Scryfall's data (or the whole card) against a definition:
/// name, mana cost, types, supertypes, subtypes, power and toughness.
fn check_face(def: &mtg_engine::CardDefinition, data: &serde_json::Value, name: &str) {
    // Rule 111.4: the data calls a token whose effect gives it no name by its
    // subtypes alone; it's named those (all of them: see below) plus "Token".
    let mut called = data["name"].as_str().unwrap().to_string();
    let subtypes = data["type_line"].as_str().unwrap().split_once(" — ");
    if def.is_token && subtypes.is_some_and(|(_, subtypes)| subtypes == called) {
        called = format!("{} Token", def.subtypes.join(" "));
    } else if def.is_token
        && let Some(copied) = called.strip_suffix(" Token")
    {
        // Rule 707.2: one that's a copy of a card has the card's name.
        called = copied.to_string();
    }
    assert_eq!(called, def.name, "{name}: name");
    let cost = def
        .mana_cost
        .as_ref()
        .map(|c| c.to_string())
        .unwrap_or_default();
    let printed = data["mana_cost"].as_str().unwrap_or("");
    assert_eq!(cost, printed, "{name}: mana cost");
    let type_line = data["type_line"].as_str().unwrap();
    // Whole words: the subtype "Lander" isn't the type "Land".
    let words: Vec<&str> = type_line.split_whitespace().collect();
    for (ty, word) in [
        (CardType::Creature, "Creature"),
        (CardType::Instant, "Instant"),
        (CardType::Sorcery, "Sorcery"),
        (CardType::Land, "Land"),
        (CardType::Artifact, "Artifact"),
        (CardType::Enchantment, "Enchantment"),
        (CardType::Planeswalker, "Planeswalker"),
        (CardType::Kindred, "Kindred"),
    ] {
        assert_eq!(
            def.has_type(ty),
            words.contains(&word),
            "{name}: type {word}"
        );
    }
    // Rule 111.4: a token an effect defines as legendary ("a legendary 5/5
    // ... token named Tuktuk the Returned") has the supertype, but
    // Scryfall's token data says so in a rules-text paragraph "<name> is
    // legendary." instead of its type line.
    let legendary_in_text = def.is_token
        && data["oracle_text"]
            .as_str()
            .and_then(|t| t.lines().next())
            .is_some_and(|first| first == format!("{} is legendary.", def.name));
    assert_eq!(
        def.is_legendary(),
        type_line.contains("Legendary") || legendary_in_text,
        "{name}: legendary"
    );
    assert_eq!(
        def.supertypes.contains(&Supertype::Basic),
        type_line.contains("Basic"),
        "{name}: basic"
    );
    for (st, word) in [(Supertype::World, "World"), (Supertype::Snow, "Snow")] {
        assert_eq!(
            def.supertypes.contains(&st),
            type_line.contains(word),
            "{name}: {word}"
        );
    }
    // Rule 205.3d: each subtype belongs to one of the card's types.
    for st in &def.subtypes {
        assert!(
            mtg_engine::subtypes::corresponds_to(st, &def.types),
            "{name}: subtype {st} doesn't go with its types"
        );
    }
    if let Some(dash) = type_line.find(" — ") {
        // Compared as text: a subtype may be two words ("Time Lord",
        // rule 205.3m).
        let subtypes = &type_line[dash + " — ".len()..];
        let mut have = def.subtypes.join(" ");
        // Rule 111.4: the printed token data lacks the Phyrexian type that
        // the Oracle text of every card making these tokens gives them
        // (Wurmcoil Engine, Carrion Call, ...).
        if def.is_token && !subtypes.starts_with("Phyrexian ") && have.starts_with("Phyrexian ") {
            have = have["Phyrexian ".len()..].to_string();
        }
        // The printed Wasteland Survival Guide lacks the Book type its maker's
        // Oracle text gives it.
        if def.is_token && have == "Book Equipment" && subtypes == "Equipment" {
            have = "Equipment".to_string();
        }
        assert_eq!(have, subtypes, "{name}: subtypes");
    }
    let pt = |key: &str| data[key].as_str().and_then(|s| s.parse::<i32>().ok());
    assert_eq!(def.power, pt("power"), "{name}: power");
    assert_eq!(def.toughness, pt("toughness"), "{name}: toughness");
}

/// Every card's Oracle text, by `oracle_id`.
fn oracle_texts() -> BTreeMap<String, String> {
    set_files()
        .iter()
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).unwrap();
            serde_json::from_str::<Vec<serde_json::Value>>(&text).unwrap()
        })
        .map(|c| {
            (
                c["oracle_id"].as_str().unwrap().to_string(),
                // A card with faces (a preparation card, rule 723) has its
                // text on the faces.
                match c["card_faces"].as_array() {
                    Some(faces) => faces
                        .iter()
                        .map(|f| f["oracle_text"].as_str().unwrap_or(""))
                        .collect::<Vec<_>>()
                        .join("\n"),
                    None => c["oracle_text"].as_str().unwrap_or("").to_string(),
                },
            )
        })
        .collect()
}

/// Every triggered and activated (non-mana) ability of an implemented card
/// carries its oracle text (`.with_text(..)` or a keyword builder), and that
/// text really is the card's.
#[test]
fn abilities_carry_their_oracle_text() {
    let oracle = oracle_texts();
    for (id, name) in &cards::implemented() {
        let def = cards::card(id).unwrap();
        // Rules 712.6 / 710.1b: a double-faced card's back face and a flip
        // card's bottom half have abilities too.
        let abilities = def.abilities.iter().chain(
            [def.back_face_definition(), def.bottom_half()]
                .into_iter()
                .flatten()
                .flat_map(|b| b.abilities.iter()),
        );
        for (i, ability) in abilities.enumerate() {
            let text = match ability {
                mtg_engine::Ability::Triggered(t) => &t.text,
                mtg_engine::Ability::Activated(a) if !a.mana_ability => &a.text,
                _ => continue,
            };
            let text = text
                .as_deref()
                .unwrap_or_else(|| panic!("{name}: ability {i} has no oracle text"));
            // A keyword builder's text carries reminder text, which some
            // printings leave out ("Flying, prowess").
            let keyword = text.split(" (").next().unwrap_or(text);
            let oracle = &oracle[id.as_str()].to_lowercase();
            assert!(
                oracle.contains(&text.to_lowercase()) || oracle.contains(&keyword.to_lowercase()),
                "{name}: ability {i}'s text isn't in its oracle text: {text:?}"
            );
        }
        // An ability a card's effect or static grants (a token copy's
        // "sacrifice this token" trigger, an aura's quoted ability) carries
        // its text too, quoted in the card's: errata to it shows here.
        // Quoted, a loyalty ability's cost is in brackets ("[−3]: Draw a
        // card.") and the last sentence's period may fall outside the quote.
        // Blitz's trigger (rule 702.152a) is its builder's, from reminder text.
        let mut nested = Vec::new();
        nested_ability_texts(&crate::common::definition_json(&def), &mut nested);
        let oracle = &oracle[id.as_str()].to_lowercase();
        for text in nested {
            if text == "When this creature dies, draw a card." {
                continue;
            }
            // A keyword builder's text carries reminder text.
            let text = text.split(" (").next().unwrap_or(&text).to_lowercase();
            let text = text.strip_suffix('.').unwrap_or(&text);
            let bracketed = match text.split_once(": ") {
                Some((cost, rest)) if cost.starts_with(['+', '−', '0']) => {
                    format!("[{cost}]: {rest}")
                }
                _ => text.to_string(),
            };
            assert!(
                oracle.contains(text) || oracle.contains(&bracketed),
                "{name}: an ability it grants has text that isn't in its oracle text: {text:?}"
            );
        }
    }
}

/// A mana ability has its line of the card's oracle text too, found when a
/// client asks for it (`queries::abilities`), so a menu of several tells
/// them apart in the card's words.
#[test]
fn mana_abilities_are_called_by_their_oracle_text() {
    // One line that's two abilities ("Add {U} or {C}{U}"), and one that's
    // quoted in a line of reminder text.
    const NO_LINE_OF_THEIR_OWN: [&str; 2] = ["Adarkar Unicorn", "Dryad Arbor"];
    let mut wrong = vec![];
    for (id, name) in cards::implemented() {
        let def = cards::card(&id).unwrap();
        let of_mana = |a: &mtg_engine::Ability| matches!(a, mtg_engine::Ability::Activated(a) if a.mana_ability);
        if NO_LINE_OF_THEIR_OWN.contains(&name.as_str())
            || !def.is_permanent_card()
            || def.split.is_some()
            || !def.abilities.iter().any(of_mana)
        {
            continue;
        }
        let s = Scenario::new()
            .battlefield(P0, std::slice::from_ref(&id))
            .build();
        let Some(on) = s
            .battlefield
            .iter()
            .find(|o| s.objects[*o].card.name == name)
        else {
            continue;
        };
        for a in queries::abilities(&s, *on, None) {
            if a.index < def.abilities.len() && a.mana_ability && a.text.is_none() {
                wrong.push(format!("{name}: {}", a.label));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The text of every triggered and activated ability in `v` (a card as
/// JSON), at any depth.
fn nested_ability_texts(v: &serde_json::Value, found: &mut Vec<String>) {
    match v {
        // A token the card makes has its own text.
        serde_json::Value::Object(m)
            if m.get("is_token") == Some(&serde_json::Value::Bool(true)) => {}
        serde_json::Value::Object(m) => {
            for (key, inner) in m {
                if (key == "Triggered" || key == "Activated")
                    && let Some(serde_json::Value::String(text)) = inner.get("text")
                {
                    found.push(text.clone());
                }
                nested_ability_texts(inner, found);
            }
        }
        serde_json::Value::Array(a) => a.iter().for_each(|v| nested_ability_texts(v, found)),
        _ => {}
    }
}

/// Rule 608.2c: a card refers to what its instructions did by name
/// (`Effect::named`), and each name it reads is given before that in the same ability.
/// The registers ("the last thing moved") are the engine's own: which one
/// holds what depends on every instruction between, so no card reads them.
#[test]
fn cards_refer_to_what_was_done_by_name() {
    const REGISTERS: [&str; 10] = [
        "LastMoved",
        "LastChosen",
        "LastSacrificed",
        "LastTapped",
        "LastCount",
        "LastExcessDamage",
        "LinkLastMoved",
        "RememberChosen",
        "Tracked",
        "TrackObjects",
    ];
    let implemented = cards::implemented()
        .into_iter()
        .map(|(id, _)| cards::card(&id).unwrap());
    let mut wrong = vec![];
    for card in implemented.chain(cards::tokens::all()) {
        let written = format!("{card:?}");
        let words: std::collections::BTreeSet<&str> = written
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .collect();
        for register in REGISTERS {
            if words.contains(register) {
                wrong.push(format!("{} reads {register}", card.name));
            }
        }
        if written.contains("Last(") {
            wrong.push(format!("{} has a filter reading a register", card.name));
        }
        for name in mtg_engine::misused_names(&card) {
            wrong.push(format!(
                "{}: nothing gives the name {:?} before it's read, or nothing reads it",
                card.name,
                name.as_str()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Rule 602.2b: what paid an activated ability's cost ("the discarded card")
/// is `Objects::PaidForCost` or `PermanentsPaidForCost`. The objects that
/// paid for the spell its source was are none of its own.
#[test]
fn activated_abilities_name_what_paid_for_them() {
    fn activated(v: &serde_json::Value, found: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(fields) => {
                if let Some(ability) = fields.get("Activated") {
                    found.push(ability.to_string());
                }
                fields.values().for_each(|v| activated(v, found));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|v| activated(v, found)),
            _ => {}
        }
    }
    let mut wrong = vec![];
    for (id, _) in cards::implemented() {
        let card = cards::card(&id).unwrap();
        let mut abilities = vec![];
        activated(&serde_json::to_value(&card).unwrap(), &mut abilities);
        for register in ["DiscardedForCost", "SacrificedForCost", "ReturnedForCost"] {
            if abilities.iter().any(|a| a.contains(register)) {
                wrong.push(format!("{} reads {register}", card.name));
            }
        }
        // What pays for it may be more than the source: the cards revealed too.
        if abilities
            .iter()
            .any(|a| a.contains("\"SacrificeThis\"") && a.contains("\"from\":\"PaidForCost\""))
        {
            wrong.push(format!("{}: `This` deals the damage", card.name));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Rule 122.1: every named counter kind a card or token writes (a
/// `CounterKind::Named`, `{"Named": "<kind>"}` in its JSON) has its words
/// in the catalog (`counter-<kind>`), so the log and the board can name it.
#[test]
fn named_counter_kinds_have_their_words() {
    fn walk(v: &serde_json::Value, found: &mut Vec<String>) {
        match v {
            serde_json::Value::Object(m) => {
                if m.len() == 1
                    && let Some(serde_json::Value::String(kind)) = m.get("Named")
                {
                    found.push(kind.clone());
                }
                m.values().for_each(|v| walk(v, found));
            }
            serde_json::Value::Array(a) => a.iter().for_each(|v| walk(v, found)),
            _ => {}
        }
    }
    let mut missing = BTreeMap::new();
    let defs = cards::implemented()
        .into_iter()
        .map(|(id, name)| (name, cards::card(&id).unwrap()))
        .chain(
            cards::tokens::all()
                .into_iter()
                .map(|t| (format!("token {}", t.name), t)),
        );
    for (name, def) in defs {
        let mut found = vec![];
        walk(&crate::common::definition_json(&def), &mut found);
        for kind in found {
            if !mtg_engine::queries::describe::named_counter_has_message(&kind) {
                missing.insert(kind, name.clone());
            }
        }
    }
    assert!(
        missing.is_empty(),
        "counter kinds with no `counter-<kind>` message in crates/core/src/i18n/en/describe.ftl (kind -> a card): {missing:?}"
    );
}

/// Blocked cards (`crates/cards/src/blocked.rs`) and excluded cards
/// (`crates/cards/src/excluded.rs`) are in some set's manifest, say what
/// they need or why they're out, and aren't playable: no definition, so
/// decks and `Scenario` refuse them.
#[test]
fn blocked_and_excluded_cards_are_known_and_unplayable() {
    let unplayable = |card: &mtg_engine::OracleId, what: &str| {
        assert!(
            !cards::printings_of(card).is_empty(),
            "{what} {card} is in no set's manifest"
        );
        assert!(cards::card(card).is_none(), "{what} {card} is implemented");
        assert_eq!(cards::deck(std::slice::from_ref(card)), Err(card.clone()));
        let refused = std::panic::catch_unwind(|| {
            mtg_engine::Scenario::new()
                .hand(mtg_engine::PlayerId(0), std::slice::from_ref(card))
                .build()
        });
        assert!(refused.is_err(), "Scenario accepted {what} {card}");
    };
    // Every card may be implemented (none blocked): then there's nothing to check.
    for b in cards::blocked() {
        assert!(!b.needs.trim().is_empty(), "{}: needs nothing", b.card);
        unplayable(&b.card, "blocked");
    }
    for e in cards::excluded() {
        unplayable(&e.card, "excluded");
    }
}

/// Every set's manifest lists exactly the printings of its data file, in
/// collector-number order, and each card's status is the registry's: a
/// definition for implemented, the blocked list's needs for blocked, the
/// excluded list's reason for excluded, and none of them for missing.
#[test]
fn manifests_list_the_data_with_the_registrys_status() {
    let mut seen = 0;
    for path in set_files() {
        let text = std::fs::read_to_string(&path).unwrap();
        let data: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
        let Some(first) = data.first() else { continue };
        let code = first["set"].as_str().unwrap();
        let manifest = cards::manifest(code).unwrap_or_else(|| panic!("no manifest for {code}"));
        assert_eq!(manifest.name, first["set_name"].as_str().unwrap());
        let mut printed: Vec<(&str, &str)> = data
            .iter()
            .map(|c| {
                (
                    c["collector_number"].as_str().unwrap(),
                    c["oracle_id"].as_str().unwrap(),
                )
            })
            .collect();
        printed.sort();
        let mut listed: Vec<(&str, &str)> = manifest
            .entries
            .iter()
            .map(|e| (e.number, e.card.as_str()))
            .collect();
        listed.sort();
        assert_eq!(listed, printed, "{code}: manifest and data differ");
        seen += 1;
        for e in manifest.entries {
            let blocked: Vec<&str> = cards::blocked()
                .filter(|b| b.card == e.card)
                .map(|b| b.needs)
                .collect();
            let expected = if cards::card(&e.card).is_some() {
                cards::Status::Implemented
            } else if !blocked.is_empty() {
                assert!(
                    matches!(e.status, cards::Status::Blocked(needs) if needs == blocked),
                    "{code} #{}: {:?}",
                    e.number,
                    e.status
                );
                continue;
            } else if let Some(reason) = cards::excluded_reason(&e.card) {
                cards::Status::Excluded(reason)
            } else {
                cards::Status::Missing
            };
            assert_eq!(e.status, expected, "{code} #{}", e.number);
        }
    }
    assert_eq!(seen, cards::sets().len());
}

/// Every constant the card store keeps in a generated file (each shard's
/// `crates/cards/sets/<code>/src/lib.rs`: `ids` and `token_ids`; the
/// helpers' `crates/cards/helpers/src/token_ids.rs`) is the data's: the
/// same name for the same oracle id as `cards::constants`. A shard writes a
/// constant once and doesn't read the data again, so a card renamed by
/// errata, or a token constant renamed because a new token shares its name,
/// shows up here: rename the card's file, or the constant where the files
/// use it (the next build rewrites the generated file).
#[test]
fn the_card_stores_constants_are_the_datas() {
    let cards_by_name: BTreeMap<&str, &str> = cards::constants::CARDS.iter().copied().collect();
    let tokens_by_name: BTreeMap<&str, &str> = cards::constants::TOKENS.iter().copied().collect();
    // (file, section, constant, oracle id)
    let mut kept: Vec<(String, &str, String, String)> = vec![];
    let mut read = |path: std::path::PathBuf, all_tokens: bool| {
        let text = std::fs::read_to_string(&path).unwrap();
        let mut section = if all_tokens { "token_ids" } else { "" };
        for line in text.lines() {
            if line.starts_with("pub(crate) mod ids {") {
                section = "ids";
            } else if line.starts_with("pub(crate) mod token_ids {") {
                section = "token_ids";
            } else if line.starts_with('}') && !all_tokens {
                section = "";
            } else if let Some(rest) = line.trim().strip_prefix("pub const ") {
                let (name, rest) = rest.split_once(':').unwrap();
                let oid = rest.split('"').nth(1).unwrap();
                kept.push((
                    path.display().to_string(),
                    section,
                    name.to_string(),
                    oid.to_string(),
                ));
            }
        }
    };
    let mut shards = 0;
    for dir in std::fs::read_dir("crates/cards/sets").unwrap() {
        read(dir.unwrap().path().join("src/lib.rs"), false);
        shards += 1;
    }
    read("crates/cards/helpers/src/token_ids.rs".into(), true);
    assert!(shards > 0 && !kept.is_empty());
    for (file, section, name, oid) in &kept {
        let table = match *section {
            "ids" => &cards_by_name,
            "token_ids" => &tokens_by_name,
            _ => panic!("{file}: `pub const {name}` outside `ids` and `token_ids`"),
        };
        assert_eq!(
            table.get(name.as_str()).copied(),
            Some(oid.as_str()),
            "{file}: {section}::{name} isn't the data's constant for {oid}"
        );
    }
}

/// The card suite is several test binaries (`[[test]]` in `Cargo.toml`,
/// `scripts/card_test_groups.py`): every card test file,
/// `tests/cards/cards_<set>_<colour>.rs`, is a module of the one binary
/// `cards_<from>_<to>` whose range holds its set's code (compared on its
/// first letters), and of no other, so no test file is left out of the
/// suite. Here because the card tier always runs `card_data::`.
#[test]
fn every_card_test_file_is_a_module_of_its_binary() {
    let manifest = std::fs::read_to_string("Cargo.toml").unwrap();
    // `[[test]]` entries: `name = "cards_<from>_<to>"`, then its root's
    // `path = "tests/cards/main_<from>_<to>.rs"`.
    let mut binaries: Vec<(String, String, String, String)> = vec![];
    let mut name = None;
    for line in manifest.lines() {
        if let Some(n) = line
            .strip_prefix("name = \"")
            .and_then(|l| l.strip_suffix('"'))
        {
            name = Some(n.to_string());
        } else if let Some(path) = line
            .strip_prefix("path = \"")
            .and_then(|l| l.strip_suffix('"'))
            && path.starts_with("tests/cards/")
            && let Some(n) = name.take()
            && n != "cards_checks"
        {
            let span: Vec<&str> = n["cards_".len()..].split('_').collect();
            let (from, to) = (span[0].to_string(), span[span.len() - 1].to_string());
            let root = std::fs::read_to_string(path).unwrap();
            binaries.push((n, from, to, root));
        }
    }
    assert!(
        binaries.len() > 1,
        "no card-test binaries found in Cargo.toml"
    );
    let holds = |code: &str, from: &str, to: &str| {
        let first = |n: usize| &code[..code.len().min(n)];
        first(from.len()) >= from && first(to.len()) <= to
    };
    let mut problems = vec![];
    for entry in std::fs::read_dir("tests/cards").unwrap() {
        let file = entry.unwrap().file_name().into_string().unwrap();
        let Some(module) = file
            .strip_prefix("cards_")
            .and_then(|f| f.strip_suffix(".rs"))
        else {
            continue;
        };
        let code = module.split('_').next().unwrap();
        let line = format!("mod cards_{module};");
        let ranges: Vec<&str> = binaries
            .iter()
            .filter(|(_, from, to, _)| holds(code, from, to))
            .map(|(n, ..)| n.as_str())
            .collect();
        let registered: Vec<&str> = binaries
            .iter()
            .filter(|(.., root)| root.lines().any(|l| l == line))
            .map(|(n, ..)| n.as_str())
            .collect();
        if ranges.len() != 1 || registered != ranges {
            problems.push(format!(
                "{file}: its set `{code}` is in the range of {ranges:?}, a module of {registered:?}"
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "card test files outside their binary (`python3 scripts/card_test_groups.py sync`):\n{}",
        problems.join("\n")
    );
}

/// Rules 201.5 / 700.4: "whenever this creature or another creature dies"
/// triggers on the source whatever types it has by then, so what the
/// alternatives share says nothing of its types: `permanent().any_of([this,
/// creature().other()])`, not `creature().any_of(..)`.
#[test]
fn this_creature_or_another_dying_asks_no_type_of_this_one() {
    use serde_json::Value;
    fn is_this(filter: &Value) -> bool {
        filter["all"].as_array().is_some_and(|all| {
            all.iter()
                .any(|p| p.get("Source").is_some_and(|s| s == "Itself"))
        })
    }
    fn asks_a_type(filter: &Value) -> bool {
        let Some(all) = filter["all"].as_array() else {
            return false;
        };
        all.iter().any(|p| p.get("Type").is_some())
            && all.iter().any(|p| {
                p.get("AnyOf")
                    .and_then(Value::as_array)
                    .is_some_and(|alternatives| alternatives.iter().any(is_this))
            })
    }
    fn walk(v: &Value) -> bool {
        match v {
            Value::Object(m) => {
                let dies = |p: &Value| p.get("From").is_some_and(|z| z == "Battlefield");
                let when = m.get("when").and_then(Value::as_array);
                when.is_some_and(|when| {
                    when.iter().any(dies)
                        && when
                            .iter()
                            .any(|p| p.get("Object").is_some_and(asks_a_type))
                }) || m.values().any(walk)
            }
            Value::Array(a) => a.iter().any(walk),
            _ => false,
        }
    }
    let wrong: Vec<String> = cards::implemented()
        .into_iter()
        .filter(|(id, _)| walk(&crate::common::definition_json(&cards::card(id).unwrap())))
        .map(|(_, name)| name)
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Rules 120.3, 608.2h: damage one sentence deals to several recipients ("3
/// damage to target creature and 2 damage to target player", "to each other
/// creature and each player") is dealt at the same time, so it's one
/// `DealDamageAtOnce` or one `DealDamage` to `DamageTo::Several`, never two
/// instructions in a row: what sees damage being dealt would trigger twice,
/// and a creature could die between them. In a row are only those the card
/// deals in turn.
#[test]
fn damage_of_one_sentence_is_dealt_at_once() {
    use serde_json::Value;
    /// How a card words a second damage dealt after the first.
    const IN_TURN: [&str; 5] = [
        ". That creature deals damage equal to its power to",
        ". Each of those creatures deals damage equal to its power to",
        ". That creature deals damage to itself",
        ". If you do, that creature deals damage equal to its power to",
        ", then each",
    ];
    fn walk(v: &Value) -> bool {
        match v {
            Value::Object(m) => {
                m.get("Sequence")
                    .and_then(Value::as_array)
                    .is_some_and(|steps| {
                        steps
                            .windows(2)
                            .any(|two| two.iter().all(|e| e.get("DealDamage").is_some()))
                    })
                    || m.values().any(walk)
            }
            Value::Array(a) => a.iter().any(walk),
            _ => false,
        }
    }
    let texts: BTreeMap<String, String> = set_files()
        .iter()
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).unwrap();
            serde_json::from_str::<Vec<Value>>(&text).unwrap()
        })
        .map(|c| (c["oracle_id"].as_str().unwrap().to_string(), c.to_string()))
        .collect();
    let wrong: Vec<String> = cards::implemented()
        .into_iter()
        .filter(|(id, _)| walk(&crate::common::definition_json(&cards::card(id).unwrap())))
        .filter(|(id, _)| !IN_TURN.iter().any(|w| texts[id.as_str()].contains(w)))
        .map(|(_, name)| name)
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// What a triggered or activated ability's text says where its definition
/// says something else, of what's easily written wrong because it plays the
/// same nearly always.
fn says_otherwise(kind: &str, text: &str, ability: &serde_json::Value) -> Option<&'static str> {
    /// What's the same as the ability resolves, whoever does what before.
    const UNCHANGING: [&str; 8] = [
        "\"YourTurn\"",
        "\"DuringStep\"",
        "\"DuringCombat\"",
        "\"EventAmount\"",
        "\"ManaFromSourcesSpentToCast\"",
        "\"PaidForCost\"",
        "\"SamePlayer\"",
        "\"StepBegan\"",
    ];
    /// `v` as JSON has one of these in it.
    fn has(v: &serde_json::Value, any: &[&str]) -> bool {
        let v = v.to_string();
        any.iter().any(|w| v.contains(w))
    }
    // The text without what it quotes and its ability word.
    let text: String = text.split('"').step_by(2).collect();
    let text = text.split(" — ").last().unwrap_or(&text);
    // Rule 603.4: a condition is checked again as the ability resolves only
    // where the text says "[trigger event], if [condition]"; "attacks a
    // player", "while ..." and the like are the trigger event's own
    // (`Trigger::While`, 603.2), checked as it triggers and never again.
    if kind == "Triggered"
        && !ability["condition"].is_null()
        && ["When", "At "].iter().any(|w| text.starts_with(w))
        && !text
            .replace("triggers only if", "triggers only")
            .contains(" if ")
        && !has(&ability["condition"], &UNCHANGING)
    {
        return Some("its condition isn't an \"if\" (603.4)");
    }
    // Rule 603.2: "[this] or another [Vampire]" is this one whatever it is
    // by then (`this_or`).
    let event = text.split(',').next().unwrap_or(text);
    if kind == "Triggered"
        && event.contains(" or another ")
        && has(&ability["trigger"], &["\"Type\"", "\"Subtype\""])
        && !has(
            &ability["trigger"],
            &["\"Itself\"", "\"EnchantedOrEquipped\""],
        )
    {
        return Some("\"this or another\" asks what this one is");
    }
    // Rule 508.1d: "attacks this turn if able" asks for one attack, not one
    // in every combat phase.
    if text.contains("attacks this turn if able")
        && has(&ability["effect"], &["\"AttacksEachCombatIfAble\""])
    {
        return Some("it attacks in every combat, not once");
    }
    // Rule 701.23: who may search and doesn't has no library to shuffle.
    if text.contains("you may search your library for")
        && has(&ability["effect"], &["\"Search\""])
        && !has(
            &ability["effect"],
            &["\"Optional\"", "\"PayOrElse\"", "\"ChoiceOf\""],
        )
    {
        return Some("the search isn't a choice");
    }
    // "Each opponent loses 1 life and you gain 1 life": 1, however much was
    // lost.
    let gains_a_number = text.match_indices("you gain ").any(|(at, gain)| {
        let rest = &text[at + gain.len()..];
        rest.starts_with(|c: char| c.is_ascii_digit()) && !rest.contains(" for each ")
    });
    if gains_a_number
        && !text.to_lowercase().contains("for each ")
        && has(
            &ability["effect"],
            &["\"GainLife\":{\"amount\":{\"Called\""],
        )
    {
        return Some("the life gained is what was lost");
    }
    None
}

#[test]
fn abilities_do_what_their_text_says() {
    use serde_json::Value;
    /// "Artifact, creature, enchantment, land, or planeswalker".
    const NAME_EACH_TYPE: [&str; 2] = ["Braids, Arisen Nightmare", "Vessel of Nascency"];
    fn walk(v: &Value, name: &str, wrong: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                for kind in ["Triggered", "Activated"] {
                    if let Some(ability) = m.get(kind)
                        && let Some(text) = ability["text"].as_str()
                        && let Some(what) = says_otherwise(kind, text, ability)
                    {
                        wrong.push(format!("{name}: {what}: {text}"));
                    }
                }
                // Rule 110.4a: a battle card is a permanent card too.
                if let Some(types) = m.get("Type").and_then(Value::as_array)
                    && [
                        "Creature",
                        "Land",
                        "Planeswalker",
                        "Enchantment",
                        "Artifact",
                    ]
                    .iter()
                    .all(|t| types.iter().any(|x| x == t))
                    && !types.iter().any(|x| x == "Battle")
                    && !NAME_EACH_TYPE.contains(&name)
                {
                    wrong.push(format!("{name}: every permanent type but battles"));
                }
                m.values().for_each(|v| walk(v, name, wrong));
            }
            Value::Array(a) => a.iter().for_each(|v| walk(v, name, wrong)),
            _ => {}
        }
    }
    let mut wrong = vec![];
    for (id, name) in cards::implemented() {
        let def = crate::common::definition_json(&cards::card(&id).unwrap());
        walk(&def, &name, &mut wrong);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How many cards are discarded or milled, how much life is lost, and
/// whether it's damage at all: a card's effects say what its text says
/// (rules 119.3, 120.1: losing life isn't being dealt damage).
#[test]
fn effects_have_the_numbers_of_their_text() {
    use serde_json::Value;
    /// The effects and the words before their number.
    const COUNTED: [(&str, &str, &str); 4] = [
        ("Discard", "count", "discard"),
        ("DiscardAtRandom", "count", "discard"),
        ("Mill", "count", "mill"),
        ("LoseLife", "amount", "lose"),
    ];
    const NUMBERS: [&str; 21] = [
        "no",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
        "twenty",
    ];
    /// The number a word is.
    fn number(word: &str) -> Option<i64> {
        let word = word.replace(',', "");
        match word.as_str() {
            "a" | "an" | "another" => Some(1),
            _ => word.parse().ok().or_else(|| {
                NUMBERS
                    .iter()
                    .position(|n| *n == word)
                    .map(|n| n.try_into().unwrap())
            }),
        }
    }
    /// Each effect with its fixed number (`DealDamage` with none), but not
    /// those of the tokens it makes, whose text isn't the card's.
    fn effects(v: &Value, found: &mut Vec<(&'static str, i64)>) {
        match v {
            Value::Object(m) => {
                if m.contains_key("DealDamage") {
                    found.push(("damage", 0));
                }
                for (effect, field, verb) in COUNTED {
                    if let Some(n) = m
                        .get(effect)
                        .and_then(|e| e[field]["Fixed"].as_i64())
                        .filter(|n| *n > 0)
                    {
                        found.push((verb, n));
                    }
                }
                m.iter()
                    .filter(|(k, _)| *k != "token")
                    .for_each(|(_, v)| effects(v, found));
            }
            Value::Array(a) => a.iter().for_each(|v| effects(v, found)),
            _ => {}
        }
    }
    /// One opponent dealt damage, of the one there is in this game.
    const COUNTS_OPPONENTS: [&str; 1] = ["Hordewing Skaab"];
    let texts = oracle_texts();
    let mut wrong = vec![];
    for (id, name) in cards::implemented() {
        let mut found = vec![];
        effects(
            &crate::common::definition_json(&cards::card(&id).unwrap()),
            &mut found,
        );
        let text = texts[id.as_str()].to_lowercase();
        let words: Vec<&str> = text.split_whitespace().collect();
        found.sort_unstable();
        found.dedup();
        for (verb, n) in found {
            let said = if verb == "damage" {
                text.contains(verb)
            } else {
                // "Discards a card", "lose an additional 2 life".
                words.windows(2).enumerate().any(|(i, w)| {
                    w[0].contains(verb)
                        && words[i + 1..]
                            .iter()
                            .take(3)
                            .any(|w| number(w.trim_end_matches(['.', ','])) == Some(n))
                })
            };
            if !said && !COUNTS_OPPONENTS.contains(&name.as_str()) {
                wrong.push(format!("{name}: {verb} {n}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Rule 109.2: "Goblins you control" are the Goblin permanents you control,
/// creatures or not (a kindred enchantment, a creature that stopped being
/// one). Only "Goblin creature" asks for a creature, or what only a creature
/// does: attack, block, be equipped.
#[test]
fn a_creature_type_alone_is_any_permanent_of_it() {
    use serde_json::Value;
    /// The creature types `v` asks for together with being a creature.
    fn creatures_of(v: &Value, found: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                if let Some(all) = m.get("all").and_then(Value::as_array)
                    && all
                        .iter()
                        .any(|p| p["Type"] == serde_json::json!(["Creature"]))
                {
                    let types = all.iter().filter_map(|p| p["Subtype"].as_array());
                    found.extend(
                        types
                            .flatten()
                            .filter_map(|t| Some(t.as_str()?.to_string())),
                    );
                }
                m.values().for_each(|v| creatures_of(v, found));
            }
            Value::Array(a) => a.iter().for_each(|v| creatures_of(v, found)),
            _ => {}
        }
    }
    let texts = oracle_texts();
    let mut wrong = vec![];
    for (id, name) in cards::implemented() {
        let mut types = vec![];
        let def = crate::common::definition_json(&cards::card(&id).unwrap());
        creatures_of(&def, &mut types);
        types.sort();
        types.dedup();
        // Without its name and its reminder text ("Assassins, ... are
        // outlaws").
        let text: String = texts[id.as_str()]
            .replace(name.as_str(), "")
            .split('(')
            .enumerate()
            .map(|(i, part)| match part.split_once(')') {
                Some((_, after)) if i > 0 => after,
                _ => part,
            })
            .collect();
        for subtype in types {
            // Rule 701.47a: amass asks for an Army creature.
            if subtype == "Army" && text.to_lowercase().contains("amass") {
                continue;
            }
            let plural = match subtype.as_str() {
                "Mouse" => "Mice".to_string(),
                "Ox" => "Oxen".to_string(),
                t => match t.strip_suffix('f') {
                    Some(stem) => format!("{stem}ves"),
                    None => format!("{t}s"),
                },
            };
            let mut said = text
                .split(['.', '\n', '"', '•'])
                .filter(|sentence| {
                    sentence
                        .split(|c: char| !c.is_alphanumeric() && c != '-')
                        .map(|word| word.strip_prefix("non-").unwrap_or(word))
                        .any(|word| word == subtype || word == plural)
                })
                .peekable();
            if said.peek().is_some()
                && said.all(|sentence| {
                    let sentence = sentence.to_lowercase();
                    !["creature", "attack", "block", "equip"]
                        .iter()
                        .any(|w| sentence.contains(w))
                })
            {
                wrong.push(format!("{name}: {subtype}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Rule 109.2: an "artifact creature" is both, and a filter's list of types
/// (`any_type`, `with_type` twice) is any one of them ("artifact or
/// creature"). The other type is `.with(Predicate::Type(..))`.
#[test]
fn an_artifact_creature_is_both() {
    use serde_json::Value;
    fn type_lists(v: &Value, found: &mut Vec<Vec<String>>) {
        match v {
            Value::Object(m) => {
                if let Some(types) = m.get("Type").and_then(Value::as_array) {
                    let types = types.iter().filter_map(Value::as_str);
                    let types: Vec<String> = types.map(str::to_lowercase).collect();
                    // "Permanent card" is every type of permanent.
                    if types.len() < 4 {
                        found.push(types);
                    }
                }
                m.values().for_each(|v| type_lists(v, found));
            }
            Value::Array(a) => a.iter().for_each(|v| type_lists(v, found)),
            _ => {}
        }
    }
    let texts = oracle_texts();
    let mut wrong = vec![];
    for (id, name) in cards::implemented() {
        let mut found = vec![];
        let def = crate::common::definition_json(&cards::card(&id).unwrap());
        type_lists(&def, &mut found);
        let text = texts[id.as_str()].to_lowercase();
        for types in found {
            for (a, b) in types.iter().flat_map(|a| types.iter().map(move |b| (a, b))) {
                let both = format!("{a} {b}");
                let apart = text.replace(&both, "");
                if a != b
                    && text.contains(&both)
                    && !(apart.contains(a.as_str()) && apart.contains(b.as_str()))
                {
                    wrong.push(format!("{name}: {both}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Rules 205.1a / 205.1b: what becomes a creature ("becomes a 4/4 red Dragon
/// creature") is no longer whatever else it was, a planeswalker or an
/// enchantment, unless the text says it keeps that: "it's still a land", "in
/// addition to its other types", "becomes a 4/4 artifact creature".
#[test]
fn what_becomes_a_creature_keeps_its_types_only_if_the_text_says_so() {
    use serde_json::Value;
    /// The texts under which `v` adds the creature type and that don't say so:
    /// the ability's own where it has one, else `text`.
    fn unsaid(v: &Value, text: &str, found: &mut Vec<String>) {
        /// The last ones are keywords that say it in their rules (702.122a,
        /// 721.2b, 701.66a, 702.113a, 701.70a).
        const KEEPS: [&str; 9] = [
            "still",
            "in addition to",
            "artifact creature",
            "also",
            "crew ",
            "station",
            "earthbend",
            "awaken",
            "assimilate",
        ];
        match v {
            Value::Object(m) => {
                // A modal ability's text ends where its modes begin.
                let own = m.get("text").and_then(Value::as_str);
                let text = own.filter(|t| !t.ends_with('—')).unwrap_or(text);
                if let Some(types) = m.get("add_types").and_then(Value::as_array)
                    && types.iter().any(|t| t == "Creature")
                    && !KEEPS.iter().any(|w| text.to_lowercase().contains(w))
                {
                    found.push(text.to_string());
                }
                m.values().for_each(|v| unsaid(v, text, found));
            }
            Value::Array(a) => a.iter().for_each(|v| unsaid(v, text, found)),
            _ => {}
        }
    }
    let texts = oracle_texts();
    let mut wrong = vec![];
    for (id, name) in cards::implemented() {
        let def = crate::common::definition_json(&cards::card(&id).unwrap());
        let mut found = vec![];
        unsaid(&def, &texts[id.as_str()], &mut found);
        wrong.extend(found.iter().map(|text| format!("{name}: {text}")));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
