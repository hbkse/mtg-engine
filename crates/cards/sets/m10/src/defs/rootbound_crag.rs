use crate::helpers::*;
use crate::ids::ROOTBOUND_CRAG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Rootbound Crag: This land enters tapped unless you control a Mountain or a Forest.
// {T}: Add {R} or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ROOTBOUND_CRAG, "Rootbound Crag")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .subtype("Mountain")
                .subtype("Forest"),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, Green]))
}
