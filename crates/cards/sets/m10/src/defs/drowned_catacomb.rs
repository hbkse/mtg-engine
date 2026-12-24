use crate::helpers::*;
use crate::ids::DROWNED_CATACOMB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Drowned Catacomb: This land enters tapped unless you control an Island or a Swamp.
// {T}: Add {U} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(DROWNED_CATACOMB, "Drowned Catacomb")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Island").subtype("Swamp"),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Black]))
}
