use crate::ids::BLIGHT_SICKLE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Blight Sickle: Equipped creature gets +1/+0 and has wither. (It deals damage to creatures in the form of -1/-1 counters.)
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BLIGHT_SICKLE, "Blight Sickle", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Wither))
}
