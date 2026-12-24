use crate::helpers::*;
use crate::ids::HINTERLAND_HARBOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Blue, Green};
use mtg_engine_core::target::ObjectFilter;

// Hinterland Harbor: This land enters tapped unless you control a Forest or an Island.
// {T}: Add {G} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(HINTERLAND_HARBOR, "Hinterland Harbor")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .subtype("Forest")
                .subtype("Island"),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[Green, Blue]))
}
