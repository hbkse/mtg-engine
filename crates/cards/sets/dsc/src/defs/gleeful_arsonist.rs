use crate::helpers::*;
use crate::ids::GLEEFUL_ARSONIST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Objects, PlayerRef, Quantity};

// Gleeful Arsonist: Whenever an opponent casts a noncreature spell, this creature deals damage equal to its power to that player.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLEEFUL_ARSONIST,
        "Gleeful Arsonist",
        "{2}{R}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, noncreature_spell()),
            vec![],
            deals_its(Objects::This, PlayerRef::Triggering, Quantity::Power),
        )
        .with_text("Whenever an opponent casts a noncreature spell, this creature deals damage equal to its power to that player."),
    )
    .with_ability(Ability::undying())
}
