use crate::helpers::*;
use crate::ids::DRANNITH_STINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Drannith Stinger: Whenever you cycle another card, this creature deals 1 damage to each opponent.
// Cycling {1}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRANNITH_STINGER,
        "Drannith Stinger",
        "{1}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(you_cycle(), vec![], damage_each_opponent(1)).with_text(
            "Whenever you cycle another card, this creature deals 1 damage to each opponent.",
        ),
    )
    .with_ability(Ability::cycling("{1}"))
}
