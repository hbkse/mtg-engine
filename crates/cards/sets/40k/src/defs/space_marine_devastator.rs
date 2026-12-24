use crate::helpers::*;
use crate::ids::SPACE_MARINE_DEVASTATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Space Marine Devastator: Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When this creature enters, create that many tokens that are copies of it.)
// Grav-cannon — When this creature enters, destroy up to one target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPACE_MARINE_DEVASTATOR,
        "Space Marine Devastator",
        "{3}{W}",
        &["Astartes", "Warrior"],
        3,
        3,
    )
    .squad("{2}")
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_enchantment()).optional()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Grav-cannon — When this creature enters, destroy up to one target artifact or enchantment."),
    )
}
