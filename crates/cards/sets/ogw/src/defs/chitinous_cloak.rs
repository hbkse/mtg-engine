use crate::ids::CHITINOUS_CLOAK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Chitinous Cloak: Equipped creature gets +2/+2 and has menace. (It can't be blocked except by two or more creatures.)
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CHITINOUS_CLOAK, "Chitinous Cloak", "{3}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
}
