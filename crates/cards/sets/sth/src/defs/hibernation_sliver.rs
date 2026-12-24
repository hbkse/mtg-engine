use crate::helpers::*;
use crate::ids::HIBERNATION_SLIVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Hibernation Sliver: All Slivers have "Pay 2 life: Return this permanent to its owner's hand."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIBERNATION_SLIVER,
        "Hibernation Sliver",
        "{U}{B}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(slivers_have(
        Ability::activated(
            vec![Cost::PayLife(2)],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Pay 2 life: Return this permanent to its owner's hand."),
    ))
}
