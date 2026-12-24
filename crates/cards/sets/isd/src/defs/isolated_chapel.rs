use crate::helpers::*;
use crate::ids::ISOLATED_CHAPEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::{Black, White};
use mtg_engine_core::target::ObjectFilter;

// Isolated Chapel: This land enters tapped unless you control a Plains or a Swamp.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ISOLATED_CHAPEL, "Isolated Chapel")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Plains").subtype("Swamp"),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Black]))
}
