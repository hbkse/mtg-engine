use crate::ids::BEHEMOTH_SLEDGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Behemoth Sledge: Equipped creature gets +2/+2 and has trample and lifelink.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BEHEMOTH_SLEDGE, "Behemoth Sledge", "{1}{G}{W}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
}
