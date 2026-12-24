use crate::ids::METEORIC_MACE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Meteoric Mace: Equipped creature gets +4/+0 and has trample.
// Equip {4}
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(METEORIC_MACE, "Meteoric Mace", "{4}{R}{R}", "{4}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(Ability::cascade())
}
