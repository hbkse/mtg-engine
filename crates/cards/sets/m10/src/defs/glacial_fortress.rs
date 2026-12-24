use crate::helpers::*;
use crate::ids::GLACIAL_FORTRESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Glacial Fortress: This land enters tapped unless you control a Plains or an Island.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(GLACIAL_FORTRESS, "Glacial Fortress")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent()
                .subtype("Plains")
                .subtype("Island"),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue]))
}
