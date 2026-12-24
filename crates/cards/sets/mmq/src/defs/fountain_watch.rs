use crate::helpers::*;
use crate::ids::FOUNTAIN_WATCH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Fountain Watch: Artifacts and enchantments you control have shroud. (They can't be the targets of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOUNTAIN_WATCH,
        "Fountain Watch",
        "{3}{W}{W}",
        &["Human", "Cleric"],
        2,
        4,
    )
    .with_ability(Ability::grant(
        artifact_or_enchantment().you_control(),
        Keyword::Shroud,
    ))
}
