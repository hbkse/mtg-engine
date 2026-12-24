use crate::helpers::*;
use crate::ids::EVOLVED_SLEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Evolved Sleeper: {B}: This creature becomes a Human Cleric with base power and toughness 2/2.
// {1}{B}: If this creature is a Cleric, put a deathtouch counter on it and it becomes a Phyrexian Human Cleric with base power and toughness 3/3.
// {1}{B}{B}: If this creature is a Phyrexian, put a +1/+1 counter on it, then you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    // Rule 205.1a: "becomes a [types]" replaces its creature types; no
    // duration, so it lasts indefinitely (611.2a).
    let becomes = |types: &[&str], pt: (i32, i32)| Effect::Continuous {
        what: Objects::This,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_subtypes: Some(types.iter().map(|t| t.to_string()).collect()),
            set_base_pt: Some(pt),
            ..Default::default()
        }),
        until_end_of_turn: false,
    };
    let is = |subtype: &str| Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::attached_self().subtype(subtype),
    };
    CardDefinition::creature(EVOLVED_SLEEPER, "Evolved Sleeper", "{B}", &["Human"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{B}")],
                vec![],
                becomes(&["Human", "Cleric"], (2, 2)),
            )
            .with_text("{B}: This creature becomes a Human Cleric with base power and toughness 2/2."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}")],
                vec![],
                Effect::when(
                    is("Cleric"),
                    Effect::seq(vec![
                        put_counters(Objects::This, named("deathtouch"), 1),
                        becomes(&["Phyrexian", "Human", "Cleric"], (3, 3)),
                    ]),
                ),
            )
            .with_text("{1}{B}: If this creature is a Cleric, put a deathtouch counter on it and it becomes a Phyrexian Human Cleric with base power and toughness 3/3."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{B}")],
                vec![],
                Effect::when(
                    is("Phyrexian"),
                    Effect::seq(vec![
                        plus_one(Objects::This, 1),
                        Effect::draw(1),
                        lose(1, PlayerRef::Controller),
                    ]),
                ),
            )
            .with_text("{1}{B}{B}: If this creature is a Phyrexian, put a +1/+1 counter on it, then you draw a card and you lose 1 life."),
        )
}
