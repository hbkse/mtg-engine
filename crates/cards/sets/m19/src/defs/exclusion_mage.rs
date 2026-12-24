use crate::ids::EXCLUSION_MAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Exclusion Mage: When this creature enters, return target creature an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXCLUSION_MAGE,
        "Exclusion Mage",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::creature().opponent_controls()],
        Effect::ReturnToHand(Objects::Target(0)),
    ).with_text("When this creature enters, return target creature an opponent controls to its owner's hand."))
}
