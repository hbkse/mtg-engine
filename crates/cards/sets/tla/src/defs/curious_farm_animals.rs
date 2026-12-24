use crate::helpers::*;
use crate::ids::CURIOUS_FARM_ANIMALS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Curious Farm Animals: When this creature dies, you gain 3 life.
// {2}, Sacrifice this creature: Destroy up to one target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURIOUS_FARM_ANIMALS,
        "Curious Farm Animals",
        "{W}",
        &["Boar", "Elk", "Bird", "Ox"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::gain_life(3))
            .with_text("When this creature dies, you gain 3 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![TargetSpec::object(artifact_or_enchantment()).optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "{2}, Sacrifice this creature: Destroy up to one target artifact or enchantment.",
        ),
    )
}
