use crate::ids::NIMBLE_BLADE_KHENRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Nimble-Blade Khenra: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMBLE_BLADE_KHENRA,
        "Nimble-Blade Khenra",
        "{1}{R}",
        &["Jackal", "Warrior"],
        1,
        3,
    )
    .with_ability(Ability::prowess())
}
