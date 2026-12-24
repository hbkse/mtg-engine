use crate::ids::BUTCHER_ORGG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Butcher Orgg: You may assign this creature's combat damage divided as you choose among defending player and/or any number of creatures they control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUTCHER_ORGG,
        "Butcher Orgg",
        "{4}{R}{R}{R}",
        &["Orgg"],
        6,
        6,
    )
    .with_ability(Ability::Static(
        StaticAbility::DivideCombatDamageAmongDefenders {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
