use crate::ids::FIRESHRIEKER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Fireshrieker: Equipped creature has double strike. Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(FIRESHRIEKER, "Fireshrieker", "{3}", "{2}")
        .with_ability(Ability::grant(ObjectFilter::attached(), DoubleStrike))
}
