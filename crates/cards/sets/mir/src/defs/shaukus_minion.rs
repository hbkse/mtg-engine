use crate::helpers::*;
use crate::ids::SHAUKUS_MINION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shauku's Minion: {B}{R}, {T}: This creature deals 2 damage to target white creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAUKUS_MINION,
        "Shauku's Minion",
        "{1}{B}{R}",
        &["Human", "Minion"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{R}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::White),
            )],
            Effect::damage(2, 0),
        )
        .with_text("{B}{R}, {T}: This creature deals 2 damage to target white creature."),
    )
}
