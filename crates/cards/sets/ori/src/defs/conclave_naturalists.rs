use crate::helpers::*;
use crate::ids::CONCLAVE_NATURALISTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Conclave Naturalists: When this creature enters, you may destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONCLAVE_NATURALISTS,
        "Conclave Naturalists",
        "{4}{G}",
        &["Dryad"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target artifact or enchantment."),
    )
}
