use crate::helpers::*;
use crate::ids::RECLAMATION_SAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Reclamation Sage: When this creature enters, you may destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECLAMATION_SAGE,
        "Reclamation Sage",
        "{2}{G}",
        &["Elf", "Shaman"],
        2,
        1,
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
