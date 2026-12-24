use crate::helpers::*;
use crate::ids::TEMPORAL_ADEPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Temporal Adept: {U}{U}{U}, {T}: Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPORAL_ADEPT,
        "Temporal Adept",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}{U}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{U}{U}{U}, {T}: Return target permanent to its owner's hand."),
    )
}
