use crate::helpers::*;
use crate::ids::WANDERBRINE_TRAPPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wanderbrine Trapper: {1}, {T}, Tap another untapped creature you control: Tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERBRINE_TRAPPER,
        "Wanderbrine Trapper",
        "{W}",
        &["Merfolk", "Scout"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::tap_matching(creatures_you_control().tapped(false).other(), 1),
            ],
            vec![TargetSpec::creature().opponent_controls()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}, {T}, Tap another untapped creature you control: Tap target creature an opponent controls."),
    )
}
