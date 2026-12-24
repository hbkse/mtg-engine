use crate::helpers::*;
use crate::ids::BRAVE_THE_SANDS;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Brave the Sands: Creatures you control have vigilance.
// Each creature you control can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BRAVE_THE_SANDS, "Brave the Sands", "{1}{W}")
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Vigilance))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: creatures_you_control(),
            restriction: Restriction::block_additional(1),
        }))
}
