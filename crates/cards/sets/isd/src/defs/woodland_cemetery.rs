use crate::helpers::*;
use crate::ids::WOODLAND_CEMETERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, Green};
use mtg_engine_core::target::ObjectFilter;

// Woodland Cemetery: This land enters tapped unless you control a Swamp or a Forest.
// {T}: Add {B} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(WOODLAND_CEMETERY, "Woodland Cemetery")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Swamp").subtype("Forest"),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Green]))
}
