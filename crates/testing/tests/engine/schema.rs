//! The engine's interface, documented in `schema/`:
//!
//! - `engine.schema.json`: a JSON Schema (draft 2020-12) of everything
//!   `apply(state, action, flags) -> state | error` takes and returns, with
//!   every type under `$defs` (doc comments become descriptions).
//! - `engine.d.ts`: the same types as a TypeScript-style overview, one
//!   line per field or variant, to read at a glance.
//!
//! Both are generated from the types. This test fails when either is out
//! of date; regenerate them with:
//!
//!     UPDATE_SCHEMA=1 cargo test --test engine -- schema::

use mtg_engine::queries;

use mtg_engine::scenario::ScenarioSpec;

use mtg_engine::{ApplyFlags, GameAction, GameState, InvalidAction};

use schemars::generate::SchemaSettings;

use serde_json::{Map, Value, json};

use std::fmt::Write;

/// The root types, in the order `apply` uses them.
fn schema() -> Value {
    let mut generator = SchemaSettings::draft2020_12().into_generator();
    let state = generator.subschema_for::<GameState>();
    let action = generator.subschema_for::<GameAction>();
    let flags = generator.subschema_for::<ApplyFlags>();
    let error = generator.subschema_for::<InvalidAction>();
    // The client queries' inputs and answers (`mtg_engine::queries`), and
    // the scenario spec a client builds a position from.
    let queries = json!({
        "target_query": generator.subschema_for::<queries::TargetQuery>(),
        "target_options": generator.subschema_for::<Vec<queries::TargetOptions>>(),
        "cast_info": generator.subschema_for::<queries::CastInfo>(),
        "pending_cast": generator.subschema_for::<Option<queries::PendingCast>>(),
        "playable_cards": generator.subschema_for::<queries::PlayableCards>(),
        "usable_elsewhere": generator.subschema_for::<Vec<queries::UsableElsewhere>>(),
        "offered_elsewhere": generator.subschema_for::<Vec<queries::OfferedElsewhere>>(),
        "modes_to_choose": generator.subschema_for::<Option<queries::ModesToChoose>>(),
        "life_payable": generator.subschema_for::<Option<queries::LifePayable>>(),
        "mana_choice": generator.subschema_for::<Option<queries::ManaChoice>>(),
        "mana_view": generator.subschema_for::<Vec<queries::ManaView>>(),
        "abilities": generator.subschema_for::<Vec<queries::AbilityInfo>>(),
        "mana_sources": generator.subschema_for::<Vec<queries::ManaSourceOption>>(),
        "triggered_mana_asked": generator.subschema_for::<Vec<queries::TriggeredManaAsk>>(),
        "special_actions": generator.subschema_for::<Vec<queries::SpecialActionInfo>>(),
        "unlock_options": generator.subschema_for::<Vec<queries::UnlockOption>>(),
        "face_up_options": generator.subschema_for::<Vec<queries::FaceUpOption>>(),
        "attack_options": generator.subschema_for::<Vec<queries::AttackOption>>(),
        "block_options": generator.subschema_for::<Vec<queries::BlockOption>>(),
        "band_options": generator.subschema_for::<Option<queries::BandOptions>>(),
        "declaration_costs": generator.subschema_for::<Vec<queries::CostChoice>>(),
        "board_view": generator.subschema_for::<std::collections::BTreeMap<u32, queries::PermanentView>>(),
        "card_summary": generator.subschema_for::<queries::CardSummary>(),
        "acting": generator.subschema_for::<Option<queries::Acting>>(),
        "turn_view": generator.subschema_for::<queries::TurnView>(),
        "dungeon_view": generator.subschema_for::<Option<queries::DungeonView>>(),
        "effects_view": generator.subschema_for::<Vec<queries::EffectView>>(),
        "log_text": generator.subschema_for::<Vec<String>>(),
        "replacement_choice_text": generator.subschema_for::<Vec<queries::ReplacementChoiceText>>(),
        "pending_description": generator.subschema_for::<Option<queries::DecisionDescription>>(),
        "request": generator.subschema_for::<Option<queries::Request>>(),
        "stack_view": generator.subschema_for::<Vec<queries::StackItemView>>(),
        "scenario": generator.subschema_for::<ScenarioSpec>(),
    });
    let defs: Map<String, Value> = generator
        .take_definitions(true)
        .into_iter()
        .collect::<std::collections::BTreeMap<_, _>>()
        .into_iter()
        .collect();
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "mtg_engine",
        "description": "apply(state: GameState, action: GameAction, flags: ApplyFlags) -> GameState, or InvalidAction when the action is rejected; `queries` are the client queries' answers (mtg_engine::queries) and the scenario spec. Every type is under $defs.",
        "type": "object",
        "properties": {
            "state": state,
            "action": action,
            "flags": flags,
            "error": error,
            "queries": {
                "type": "object",
                "properties": queries,
            },
        },
        "$defs": defs,
    })
}

/// A JSON Schema as a TypeScript-style type expression.
fn ty(s: &Value) -> String {
    if let Some(r) = s.get("$ref").and_then(Value::as_str) {
        return r.rsplit('/').next().unwrap().to_string();
    }
    if let Some(c) = s.get("const") {
        return c.to_string();
    }
    if let Some(e) = s.get("enum").and_then(Value::as_array) {
        return e
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join(" | ");
    }
    for key in ["oneOf", "anyOf"] {
        if let Some(options) = s.get(key).and_then(Value::as_array) {
            return options.iter().map(ty).collect::<Vec<_>>().join(" | ");
        }
    }
    match s.get("type") {
        Some(Value::Array(types)) => types
            .iter()
            .map(|t| ty(&with_type(s, t)))
            .collect::<Vec<_>>()
            .join(" | "),
        Some(Value::String(t)) => match t.as_str() {
            "integer" | "number" => match s.get("format").and_then(Value::as_str) {
                Some("uint") => "usize".to_string(),
                Some("int") => "isize".to_string(),
                Some(f) => f.replace("uint", "u").replace("int", "i"),
                None => t.clone(),
            },
            "array" => {
                if let Some(items) = s.get("prefixItems").and_then(Value::as_array) {
                    format!("[{}]", items.iter().map(ty).collect::<Vec<_>>().join(", "))
                } else {
                    let item = s.get("items").map_or("unknown".into(), ty);
                    if item.contains(' ') {
                        format!("({item})[]")
                    } else {
                        format!("{item}[]")
                    }
                }
            }
            "object" => object(s, 0),
            other => other.to_string(),
        },
        _ => "unknown".to_string(),
    }
}

fn with_type(s: &Value, t: &Value) -> Value {
    let mut one = s.clone();
    one["type"] = t.clone();
    one
}

/// An object type: its properties inline, or a map.
fn object(s: &Value, indent: usize) -> String {
    let Some(props) = s.get("properties").and_then(Value::as_object) else {
        // A map: string keys, or keys matching a pattern (integer ids).
        if let Some(v) = s.get("additionalProperties").filter(|v| v.is_object()) {
            return format!("{{ [key: string]: {} }}", ty(v));
        }
        if let Some((pattern, v)) = s
            .get("patternProperties")
            .and_then(Value::as_object)
            .and_then(|p| p.iter().next())
        {
            let key = if pattern == "^\\d+$" {
                "`${number}`"
            } else {
                "string"
            };
            return format!("{{ [key: {key}]: {} }}", ty(v));
        }
        return "{}".to_string();
    };
    let required: Vec<&str> = s
        .get("required")
        .and_then(Value::as_array)
        .map(|r| r.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let fields: Vec<String> = props
        .iter()
        .map(|(name, p)| {
            let opt = if required.contains(&name.as_str()) {
                ""
            } else {
                "?"
            };
            format!("{name}{opt}: {}", ty(p))
        })
        .collect();
    let one_line = format!("{{ {} }}", fields.join(", "));
    if one_line.len() + indent <= 100 {
        return one_line;
    }
    let pad = " ".repeat(indent + 2);
    let mut out = "{\n".to_string();
    for (p, field) in props.values().zip(&fields) {
        if let Some(d) = summary(p) {
            let _ = writeln!(out, "{pad}/** {d} */");
        }
        let _ = writeln!(out, "{pad}{field};");
    }
    out + &" ".repeat(indent) + "}"
}

/// The first sentence (or line) of a description.
fn summary(s: &Value) -> Option<String> {
    let d = s.get("description")?.as_str()?;
    let para = d.split("\n\n").next().unwrap().replace('\n', " ");
    let first = match para.find(". ") {
        Some(i) => &para[..=i],
        None => &para,
    };
    Some(first.trim().to_string())
}

/// `engine.d.ts`: every type, one declaration each; an enum's variants go
/// one per line with their summaries.
fn overview(schema: &Value) -> String {
    let mut out = String::from(
        "// Generated by `UPDATE_SCHEMA=1 cargo test --test engine -- schema::` from the engine's types;\n\
         // see engine.schema.json for the full descriptions. Do not edit.\n\
         //\n\
         // apply(state: GameState, action: GameAction, flags: ApplyFlags)\n\
         //   -> GameState, or InvalidAction when the action is rejected.\n\
         // Client queries (mtg_engine::queries) answer with the types after\n\
         // them: TargetOptions, CastInfo, PendingCast, AbilityInfo, ...\n\
         // Enums are externally tagged: a unit variant is its name as a string,\n\
         // any other variant an object with the variant name as its one key.\n",
    );
    let defs = schema["$defs"].as_object().unwrap();
    let roots = [
        "GameState",
        "GameAction",
        "ApplyFlags",
        "InvalidAction",
        "TargetQuery",
        "TargetOptions",
        "CastInfo",
        "PendingCast",
        "AbilityInfo",
        "CostChoice",
        "ManaSourceOption",
        "TriggeredManaAsk",
        "SpecialActionInfo",
        "UnlockOption",
        "FaceUpOption",
        "AttackOption",
        "BlockOption",
        "BandOptions",
        "PermanentView",
        "CardSummary",
        "Acting",
        "TurnView",
        "LifePayable",
        "ModesToChoose",
        "ManaChoice",
        "ManaView",
        "DungeonView",
        "EffectView",
        "DecisionDescription",
        "StackItemView",
        "ScenarioSpec",
    ];
    let mut names: Vec<&String> = defs.keys().collect();
    names.sort_by_key(|n| {
        (
            roots.iter().position(|r| r == n).unwrap_or(roots.len()),
            n.as_str(),
        )
    });
    for name in names {
        let def = &defs[name];
        out.push('\n');
        if let Some(d) = summary(def) {
            let _ = writeln!(out, "/** {d} */");
        }
        let variants = def
            .get("oneOf")
            .or_else(|| def.get("anyOf"))
            .and_then(Value::as_array);
        match variants {
            Some(vs) if vs.len() > 1 => {
                let _ = writeln!(out, "type {name} =");
                for v in vs {
                    let body = match v.get("properties").and_then(Value::as_object) {
                        // Externally tagged: `{ Variant: payload }`.
                        Some(p) if p.len() == 1 && v.get("type") == Some(&json!("object")) => {
                            let (tag, payload) = p.iter().next().unwrap();
                            let inner = if payload.get("properties").is_some() {
                                object(payload, 2)
                            } else {
                                ty(payload)
                            };
                            format!("{{ {tag}: {inner} }}")
                        }
                        _ => ty(v),
                    };
                    let note = summary(v).map(|d| format!("  // {d}")).unwrap_or_default();
                    let _ = writeln!(out, "  | {body}{note}");
                }
            }
            _ => {
                let body = if def.get("properties").is_some() {
                    object(def, 0)
                } else {
                    ty(def)
                };
                let _ = writeln!(out, "type {name} = {body};");
            }
        }
    }
    out
}

#[test]
fn committed_schemas_match_the_types() {
    let schema = schema();
    let files = [
        (
            "engine.schema.json",
            serde_json::to_string_pretty(&schema).unwrap() + "\n",
        ),
        ("engine.d.ts", overview(&schema)),
    ];
    let dir = format!("{}/../../schema", env!("CARGO_MANIFEST_DIR"));
    let mut stale = vec![];
    for (file, generated) in files {
        let path = format!("{dir}/{file}");
        if std::env::var_os("UPDATE_SCHEMA").is_some() {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(&path, &generated).unwrap();
        } else if std::fs::read_to_string(&path).unwrap_or_default() != generated {
            stale.push(file);
        }
    }
    assert!(
        stale.is_empty(),
        "schema/{stale:?} out of date with the types; regenerate with \
         `UPDATE_SCHEMA=1 cargo test --test engine -- schema::`"
    );
}
