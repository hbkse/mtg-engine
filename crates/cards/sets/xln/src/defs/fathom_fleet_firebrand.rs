use crate::helpers::*;
use crate::ids::FATHOM_FLEET_FIREBRAND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Fathom Fleet Firebrand: {1}{R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FATHOM_FLEET_FIREBRAND,
        "Fathom Fleet Firebrand",
        "{1}{R}",
        &["Human", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
}
