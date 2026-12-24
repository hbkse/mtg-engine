use crate::helpers::*;
use crate::ids::MOONLIT_SCAVENGERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Moonlit Scavengers: When this creature enters, if you control an artifact or enchantment, return target creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONLIT_SCAVENGERS,
        "Moonlit Scavengers",
        "{5}{U}",
        &["Merfolk", "Rogue"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            you_control_one(artifact_or_enchantment()),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if you control an artifact or enchantment, return target creature an opponent controls to its owner's hand."),
    )
}
