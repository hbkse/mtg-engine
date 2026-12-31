use crate::helpers::*;
use crate::ids::VENERATED_STORMSINGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Venerated Stormsinger: Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior creature token. Sacrifice it at the beginning of the next end step.)
// Whenever this creature or another creature you control dies, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENERATED_STORMSINGER,
        "Venerated Stormsinger",
        "{3}{B}",
        &["Orc", "Cleric"],
        3,
        3,
    )
    .with_ability(Ability::mobilize(1))
    .with_ability(
        Ability::triggered(Trigger::dies(this_or(creatures_you_control())), vec![], drain(1))
            .with_text("Whenever this creature or another creature you control dies, each opponent loses 1 life and you gain 1 life."),
    )
}
