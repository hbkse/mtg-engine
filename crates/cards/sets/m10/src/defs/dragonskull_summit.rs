use crate::helpers::*;
use crate::ids::DRAGONSKULL_SUMMIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Dragonskull Summit: This land enters tapped unless you control a Swamp or a Mountain.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(DRAGONSKULL_SUMMIT, "Dragonskull Summit")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .subtype("Swamp")
                .subtype("Mountain"),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[Black, Red]))
}
