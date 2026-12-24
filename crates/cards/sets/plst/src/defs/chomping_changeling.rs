use crate::helpers::*;
use crate::ids::CHOMPING_CHANGELING;
use mtg_engine_core::ability::{Ability, Keyword::Changeling, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Chomping Changeling: Changeling (This card is every creature type.)
// When this creature enters, destroy up to one target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHOMPING_CHANGELING,
        "Chomping Changeling",
        "{2}{G}",
        &["Shapeshifter"],
        1,
        2,
    )
    .with_keywords(&[Changeling])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment()).optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy up to one target artifact or enchantment."),
    )
}
