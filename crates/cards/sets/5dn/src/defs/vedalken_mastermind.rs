use crate::helpers::*;
use crate::ids::VEDALKEN_MASTERMIND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vedalken Mastermind: {U}, {T}: Return target permanent you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_MASTERMIND,
        "Vedalken Mastermind",
        "{U}{U}",
        &["Vedalken", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{U}, {T}: Return target permanent you control to its owner's hand."),
    )
}
