use crate::helpers::*;
use crate::ids::MIRRAN_BARDICHE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mirran Bardiche: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Equipped creature gets +2/+1 and has vigilance.
// Equip {3}{W} ({3}{W}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MIRRAN_BARDICHE, "Mirran Bardiche", "{4}{W}", "{3}{W}")
        .with_ability(for_mirrodin())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
}
