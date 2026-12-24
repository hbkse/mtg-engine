use crate::ids::RAMOSIAN_GREATSWORD;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Convoke, Trample},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ramosian Greatsword: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Equipped creature gets +3/+1 and has trample.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RAMOSIAN_GREATSWORD, "Ramosian Greatsword", "{4}{R}", "{2}")
        .with_keywords(&[Convoke])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
}
