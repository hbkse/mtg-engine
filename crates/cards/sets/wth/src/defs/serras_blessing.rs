use crate::helpers::*;
use crate::ids::SERRAS_BLESSING;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;

// Serra's Blessing: Creatures you control have vigilance. (Attacking doesn't cause them to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SERRAS_BLESSING, "Serra's Blessing", "{1}{W}")
        .with_ability(Ability::grant(creatures_you_control(), Vigilance))
}
