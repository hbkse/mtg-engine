use crate::helpers::*;
use crate::ids::GOLDWARDENS_HELM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Goldwarden's Helm: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Equipped creature gets +0/+1.
// Equip {1}{W} ({1}{W}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GOLDWARDENS_HELM, "Goldwarden's Helm", "{2}{W}", "{1}{W}")
        .with_ability(for_mirrodin())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 1))
}
