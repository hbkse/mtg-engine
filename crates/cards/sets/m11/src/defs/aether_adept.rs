use crate::ids::AETHER_ADEPT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aether Adept: When this creature enters, return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHER_ADEPT,
        "Aether Adept",
        "{1}{U}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target creature to its owner's hand."),
    )
}
