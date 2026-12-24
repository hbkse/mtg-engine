use crate::helpers::*;
use crate::ids::TOPH_EARTHBENDING_MASTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Toph, Earthbending Master: Landfall — Whenever a land you control enters, you get an experience counter.
// Whenever you attack, earthbend X, where X is the number of experience counters you have. (Target land you control becomes a 0/0 creature with haste that's still a land. Put X +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPH_EARTHBENDING_MASTER,
        "Toph, Earthbending Master",
        "{3}{G}",
        &["Human", "Warrior", "Ally"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::experience(PlayerRef::Controller, 1),
        )
        .with_text("Landfall — Whenever a land you control enters, you get an experience counter."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![land_you_control()],
            Effect::earthbend_by(0, Amount::experience(PlayerRef::Controller)),
        )
        .with_text("Whenever you attack, earthbend X, where X is the number of experience counters you have."),
    )
}
