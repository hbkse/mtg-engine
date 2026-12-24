use crate::ids::BASILISK_COLLAR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Basilisk Collar: Equipped creature has deathtouch and lifelink. Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BASILISK_COLLAR, "Basilisk Collar", "{1}", "{2}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Deathtouch))
        .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
}
