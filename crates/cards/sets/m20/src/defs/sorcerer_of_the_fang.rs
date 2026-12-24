use crate::helpers::*;
use crate::ids::SORCERER_OF_THE_FANG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, TargetFilter, TargetSpec};

// Sorcerer of the Fang: {5}{B}, {T}: This creature deals 2 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SORCERER_OF_THE_FANG,
        "Sorcerer of the Fang",
        "{1}{B}",
        &["Human", "Wizard", "Sorcerer"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{B}"), Cost::Tap],
            vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                TargetFilter::Player(ControllerFilter::Opponent),
                TargetFilter::Object(planeswalker()),
            ]))],
            Effect::damage(2, 0),
        )
        .with_text("{5}{B}, {T}: This creature deals 2 damage to target opponent or planeswalker."),
    )
}
