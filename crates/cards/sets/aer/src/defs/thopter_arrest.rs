use crate::helpers::*;
use crate::ids::THOPTER_ARREST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thopter Arrest: When this enchantment enters, exile target artifact or creature an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THOPTER_ARREST, "Thopter Arrest", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_creature().opponent_controls())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this enchantment enters, exile target artifact or creature an opponent controls until this enchantment leaves the battlefield."),
    )
}
