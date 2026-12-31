//! Actions in words, by card name, for reports and for comparing lines.
//!
//! A line's **signature** is the multiset of its actions' descriptions
//! (passes left out), each prefixed with the step it was taken in: two lines
//! with the same signature do the same things in the same steps, differing
//! only in order within a step, in which identical permanents pay the mana,
//! and in when priority was passed. Wins are grouped by signature.

use mtg_engine_core::action::AdditionalCost;
use mtg_engine_core::target::Target;
use mtg_engine_core::{AttackTarget, GameAction, GameState, ObjectId, PlayerId};

use crate::play::{LineStep, YOU};

fn name(s: &GameState, id: ObjectId) -> String {
    s.object(id)
        .map(|o| o.card.name.clone())
        .unwrap_or_else(|| format!("#{}", id.0))
}

fn player(p: PlayerId) -> &'static str {
    if p == YOU { "you" } else { "opponent" }
}

fn target(s: &GameState, t: &Target) -> String {
    match t {
        Target::Object(o) => name(s, *o),
        Target::Player(p) => player(*p).to_string(),
        Target::Unchosen => "-".into(),
    }
}

fn targets(s: &GameState, ts: &[Target]) -> String {
    ts.iter()
        .map(|t| target(s, t))
        .collect::<Vec<_>>()
        .join(", ")
}

fn costs(s: &GameState, additional: &[AdditionalCost]) -> String {
    let mut out = vec![];
    for c in additional {
        let w = match c {
            AdditionalCost::ManaCombination { .. }
            | AdditionalCost::TriggeredManaChoice { .. }
            | AdditionalCost::DeclineTriggeredMana { .. }
            | AdditionalCost::ManaAbilityX { .. }
            | AdditionalCost::OwnManaChoice { .. }
            | AdditionalCost::ManaAbilityPlayer { .. }
            | AdditionalCost::ManaAbilityChoice { .. } => continue,
            AdditionalCost::Sacrifice(o) => format!("sacrifice {}", name(s, *o)),
            AdditionalCost::Discard(o) => format!("discard {}", name(s, *o)),
            AdditionalCost::Exile(o) => format!("exile {}", name(s, *o)),
            AdditionalCost::Tap(os) => format!(
                "tap {}",
                os.iter().map(|o| name(s, *o)).collect::<Vec<_>>().join("+")
            ),
            AdditionalCost::RemoveCountersOfKind(from) => {
                let from: Vec<String> = from
                    .iter()
                    .map(|(o, kind, n)| format!("[{}, {}, {n}]", name(s, *o), plain(kind)))
                    .collect();
                format!("RemoveCountersOfKind [{}]", from.join(", "))
            }
            AdditionalCost::ManaForCounters { source, amount } => {
                format!(
                    "ManaForCounters amount {amount} source {}",
                    name(s, *source)
                )
            }
            // Positions, amounts and players.
            AdditionalCost::Kicker { .. }
            | AdditionalCost::KickerAt(_)
            | AdditionalCost::Offspring(_)
            | AdditionalCost::Replicate { .. }
            | AdditionalCost::Repeatable { .. }
            | AdditionalCost::OneOf(_)
            | AdditionalCost::Gift(_)
            | AdditionalCost::Assist(_) => plain(c),
            // Every number in the others is an object's id.
            other => in_words(&serde_json::to_value(other).unwrap_or_default(), &|n| {
                name(s, ObjectId(n as u32))
            }),
        };
        out.push(w);
    }
    out.join("; ")
}

/// A JSON value in words, each number as `number` says it.
fn in_words(v: &serde_json::Value, number: &impl Fn(u64) -> String) -> String {
    match v {
        serde_json::Value::Number(n) => n.as_u64().map_or_else(|| n.to_string(), number),
        serde_json::Value::Array(a) => format!(
            "[{}]",
            a.iter()
                .map(|x| in_words(x, number))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        serde_json::Value::Object(m) => m
            .iter()
            .map(|(k, x)| format!("{k} {}", in_words(x, number)))
            .collect::<Vec<_>>()
            .join(" "),
        other => other.to_string().trim_matches('"').to_string(),
    }
}

/// `v` in words, its numbers as they are.
fn plain(v: &impl serde::Serialize) -> String {
    in_words(&serde_json::to_value(v).unwrap_or_default(), &|n| {
        n.to_string()
    })
}

/// A JSON value with object ids replaced by card names (best effort: any
/// number that names an object, but the smallest, which are more often
/// players, positions and amounts).
fn relabel(s: &GameState, v: &serde_json::Value) -> String {
    in_words(v, &|n| {
        s.object(ObjectId(n as u32))
            .filter(|_| n > 3)
            .map_or_else(|| n.to_string(), |o| o.card.name.clone())
    })
}

/// The action in words; `None` for a pass of priority.
pub fn describe(s: &GameState, a: &GameAction) -> Option<String> {
    let by = |permission: Option<ObjectId>| {
        permission.map_or(String::new(), |p| format!(" by {}", name(s, p)))
    };
    let text = match a {
        GameAction::PassPriority { .. } => return None,
        GameAction::PlayLand {
            card, permission, ..
        } => {
            let card = card.object().map_or("?".into(), |o| name(s, o));
            format!("play {card}{}", by(*permission))
        }
        GameAction::CastSpell {
            card,
            targets: ts,
            x,
            payment,
            mode,
            modes,
            back_face,
            adventure,
            half,
            fused,
            prototyped,
            permission,
            ..
        } => {
            let mut w = format!("cast {}", card.object().map_or("?".into(), |o| name(s, o)));
            w.push_str(&by(*permission));
            if *back_face {
                w.push_str(" (back face)");
            }
            if *adventure {
                w.push_str(" (adventure)");
            }
            if let Some(h) = half {
                w.push_str(&format!(" ({h:?} half)"));
            }
            if *fused {
                w.push_str(" (fused)");
            }
            if *prototyped {
                w.push_str(" (prototyped)");
            }
            if let Some(m) = mode {
                w.push_str(&format!(" mode {m}"));
            }
            if !modes.is_empty() {
                w.push_str(&format!(" modes {modes:?}"));
            }
            if *x > 0 {
                w.push_str(&format!(" X={x}"));
            }
            if let Some(alt) = payment.alternative {
                w.push_str(&format!(" for {alt:?}"));
            }
            if !ts.is_empty() {
                w.push_str(&format!(" → {}", targets(s, ts)));
            }
            let c = costs(s, &payment.additional);
            if !c.is_empty() {
                w.push_str(&format!(" [{c}]"));
            }
            if payment.phyrexian_life > 0 {
                w.push_str(&format!(
                    " [{} life for Phyrexian mana]",
                    payment.phyrexian_life * 2
                ));
            }
            w
        }
        GameAction::ActivateAbility {
            source,
            ability,
            targets: ts,
            payment,
            mana_choice,
            x,
            mode,
            ..
        } => {
            let mut w = format!("activate {} #{ability}", name(s, *source));
            if let Some(m) = mana_choice {
                w.push_str(&format!(" for {m:?}"));
            }
            if let Some(m) = mode {
                w.push_str(&format!(" mode {m}"));
            }
            if *x > 0 {
                w.push_str(&format!(" X={x}"));
            }
            if !ts.is_empty() {
                w.push_str(&format!(" → {}", targets(s, ts)));
            }
            let c = costs(s, &payment.additional);
            if !c.is_empty() {
                w.push_str(&format!(" [{c}]"));
            }
            w
        }
        GameAction::DeclareAttackers {
            attackers,
            enlist,
            exert,
            bands,
            ..
        } => {
            if attackers.is_empty() {
                "attack with nothing".into()
            } else {
                let mut names: Vec<String> = attackers
                    .iter()
                    .map(|a| {
                        let t = match &a.target {
                            AttackTarget::Player(p) => player(*p).to_string(),
                            AttackTarget::Planeswalker(o) | AttackTarget::Battle(o) => name(s, *o),
                            // Never declared: what it attacked left combat (506.4c).
                            AttackTarget::Nothing { .. } => "nothing".to_string(),
                        };
                        let mut n = name(s, a.attacker);
                        if exert.contains(&a.attacker) {
                            n.push_str(" (exerted)");
                        }
                        if t != "opponent" {
                            n.push_str(&format!(" → {t}"));
                        }
                        n
                    })
                    .collect();
                names.sort();
                let mut w = format!("attack with {}", names.join(", "));
                for e in enlist {
                    w.push_str(&format!(
                        "; {} enlists {}",
                        name(s, e.attacker),
                        name(s, e.creature)
                    ));
                }
                for band in bands {
                    let names: Vec<String> = band.iter().map(|id| name(s, *id)).collect();
                    w.push_str(&format!("; a band of {}", names.join(" and ")));
                }
                w
            }
        }
        GameAction::ChooseTargets { targets: ts, .. } => format!("targets → {}", targets(s, ts)),
        GameAction::ChooseOption { option, .. } => {
            let labels = mtg_engine_core::queries::choice_labels(s);
            match labels.get(*option).filter(|l| !l.is_empty()) {
                Some(l) => format!("choose \"{l}\""),
                None => format!("choose option {option}"),
            }
        }
        GameAction::ChooseObjects { objects, .. } => format!(
            "choose {}",
            if objects.is_empty() {
                "nothing".to_string()
            } else {
                objects
                    .iter()
                    .map(|o| name(s, *o))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        ),
        GameAction::AssignCombatDamage { assignment, .. } => format!(
            "assign damage {}",
            assignment
                .iter()
                .map(|d| format!("{} to {}", d.amount, target(s, &d.target)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        GameAction::PayCost { payment, .. } => match payment {
            None => "decline to pay".into(),
            Some(p) => {
                let c = costs(s, &p.additional);
                if c.is_empty() {
                    "pay".into()
                } else {
                    format!("pay [{c}]")
                }
            }
        },
        GameAction::ChooseName { name, .. } => format!("name {name}"),
        GameAction::Plot { card, .. } => format!("plot {}", name(s, *card)),
        GameAction::Foretell { card, .. } => format!("foretell {}", name(s, *card)),
        GameAction::Suspend { card, .. } => format!("suspend {}", name(s, *card)),
        GameAction::TurnFaceUp { permanent, .. } => {
            format!("turn {} face up", name(s, *permanent))
        }
        GameAction::WithReplacementOrder {
            action,
            replacement_order,
        } => format!(
            "{} (replacement order {:?})",
            describe(s, action).unwrap_or_default(),
            replacement_order
                .iter()
                .map(|o| &o.order)
                .collect::<Vec<_>>()
        ),
        other => relabel(s, &serde_json::to_value(other).unwrap_or_default()),
    };
    Some(format!("{:?}: {text}", s.turn.step))
}

/// A line step in words (`None` for a pass).
pub fn describe_step(s: &GameState, step: &LineStep) -> Option<String> {
    match step {
        LineStep::Action(a) => describe(s, a),
        LineStep::Order { order_triggers } => Some(format!(
            "{:?}: order triggers {}",
            s.turn.step,
            order_triggers
                .order
                .iter()
                .map(|id| {
                    let e = s.stack.iter().find(|e| e.ability_id == Some(*id));
                    e.and_then(|e| e.text.clone())
                        .or_else(|| {
                            e.and_then(|e| serde_json::to_value(&e.source).ok())
                                .map(|v| relabel(s, &v))
                        })
                        .unwrap_or_else(|| name(s, *id))
                })
                .collect::<Vec<_>>()
                .join(" / ")
        )),
    }
}

/// The card names an action names (what it casts, activates, plays,
/// targets, pays with), for red-herring reports.
pub fn cards_named(s: &GameState, a: &GameAction) -> Vec<String> {
    let mut ids: Vec<ObjectId> = vec![];
    let v = serde_json::to_value(a).unwrap_or_default();
    fn walk(v: &serde_json::Value, key: &str, out: &mut Vec<ObjectId>) {
        match v {
            serde_json::Value::Number(n) => {
                if !matches!(
                    key,
                    "player"
                        | "ability"
                        | "x"
                        | "mode"
                        | "modes"
                        | "option"
                        | "amount"
                        | "times"
                        | "instance"
                        | "index"
                        | "phyrexian_life"
                        | "pool"
                        | "order"
                        | "choice"
                        | "outside"
                ) && let Some(n) = n.as_u64()
                {
                    out.push(ObjectId(n as u32));
                }
            }
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, key, out)),
            serde_json::Value::Object(m) => m.iter().for_each(|(k, x)| walk(x, k, out)),
            _ => {}
        }
    }
    walk(&v, "", &mut ids);
    // Mana sources aren't "used" cards.
    if let Some(p) = match a {
        GameAction::CastSpell { payment, .. } | GameAction::ActivateAbility { payment, .. } => {
            Some(payment)
        }
        _ => None,
    } {
        for m in &p.mana_sources {
            if let Some(i) = ids.iter().position(|x| *x == m.source) {
                ids.remove(i);
            }
        }
    }
    let mut names: Vec<String> = ids
        .into_iter()
        .filter_map(|o| s.object(o).map(|o| o.card.name.clone()))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// Whether `a` activates a mana ability (rule 605.1a): mana floated is a
/// payment detail, left out of a line's signature.
pub fn is_mana_ability(s: &GameState, a: &GameAction) -> bool {
    match a {
        GameAction::ActivateAbility {
            source, ability, ..
        } => matches!(
            s.abilities_of(*source).get(*ability),
            Some(mtg_engine_core::Ability::Activated(x)) if x.mana_ability
        ),
        _ => false,
    }
}

/// The steps in words for a line's signature: passes, mana abilities and
/// trigger orders left out (the order of triggered abilities is a choice
/// within the line, like which lands pay).
pub fn signature_words(s: &GameState, steps: &[LineStep]) -> Vec<String> {
    let mut st = s.clone();
    let mut out = vec![];
    for step in steps {
        let skipped = match step {
            LineStep::Action(a) => is_mana_ability(&st, a),
            LineStep::Order { .. } => true,
        };
        if !skipped && let Some(w) = describe_step(&st, step) {
            out.push(w);
        }
        if let LineStep::Order { order_triggers } = step
            && let Ok(next) = crate::play::order_triggers_in(&st, order_triggers)
        {
            st = next;
        }
    }
    out
}
