use crate::helpers::*;
use crate::ids::RAMBUNCTIOUS_MUTT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rambunctious Mutt: When this creature enters, destroy target artifact or enchantment an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMBUNCTIOUS_MUTT,
        "Rambunctious Mutt",
        "{3}{W}{W}",
        &["Dog"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment().opponent_controls())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target artifact or enchantment an opponent controls."),
    )
}
