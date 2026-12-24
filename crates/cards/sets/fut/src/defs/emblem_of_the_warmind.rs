use crate::helpers::*;
use crate::ids::EMBLEM_OF_THE_WARMIND;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Emblem of the Warmind: Enchant creature you control
// Creatures you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EMBLEM_OF_THE_WARMIND,
        "Emblem of the Warmind",
        "{1}{R}",
        creatures_you_control(),
    )
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Haste))
}
