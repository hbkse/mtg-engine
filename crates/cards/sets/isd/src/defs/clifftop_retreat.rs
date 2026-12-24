use crate::helpers::*;
use crate::ids::CLIFFTOP_RETREAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Red, White};
use mtg_engine_core::target::ObjectFilter;

// Clifftop Retreat: This land enters tapped unless you control a Mountain or a Plains.
// {T}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(CLIFFTOP_RETREAT, "Clifftop Retreat")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .subtype("Mountain")
                .subtype("Plains"),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[Red, White]))
}
