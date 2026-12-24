use crate::helpers::*;
use crate::ids::SULFUR_FALLS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Red};
use mtg_engine_core::target::ObjectFilter;

// Sulfur Falls: This land enters tapped unless you control an Island or a Mountain.
// {T}: Add {U} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SULFUR_FALLS, "Sulfur Falls")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .subtype("Island")
                .subtype("Mountain"),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[Blue, Red]))
}
