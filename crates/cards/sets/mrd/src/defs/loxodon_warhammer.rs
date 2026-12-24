use crate::ids::LOXODON_WARHAMMER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Loxodon Warhammer: Equipped creature gets +3/+0 and has trample and lifelink.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LOXODON_WARHAMMER, "Loxodon Warhammer", "{3}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
        .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
}
