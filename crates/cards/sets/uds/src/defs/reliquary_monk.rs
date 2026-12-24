use crate::helpers::*;
use crate::ids::RELIQUARY_MONK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Reliquary Monk: When this creature dies, destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RELIQUARY_MONK,
        "Reliquary Monk",
        "{2}{W}",
        &["Human", "Monk", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature dies, destroy target artifact or enchantment."),
    )
}
