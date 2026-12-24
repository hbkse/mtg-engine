use crate::ids::MASK_OF_AVACYN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Mask of Avacyn: Equipped creature gets +1/+2 and has hexproof. (It can't be the target of spells or abilities your opponents control.)
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MASK_OF_AVACYN, "Mask of Avacyn", "{2}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Hexproof))
}
