use crate::helpers::*;
use crate::ids::EARTH_KINGDOM_GENERAL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Earth Kingdom General: When this creature enters, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
// Whenever you put one or more +1/+1 counters on a creature, you may gain that much life. Do this only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTH_KINGDOM_GENERAL,
        "Earth Kingdom General",
        "{3}{G}",
        &["Human", "Soldier", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![land_you_control()],
            Effect::earthbend(0, 2),
        )
        .with_text("When this creature enters, earthbend 2."),
    )
    .with_ability(
        // Rule 603.2h: once the life was gained this turn, it no longer
        // triggers.
        Ability::triggered(
            Trigger::counters_put(ObjectFilter::creature(), CounterKind::PlusOnePlusOne, Who::You),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::EventAmount,
                    },
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever you put one or more +1/+1 counters on a creature, you may gain that much life. Do this only once each turn."),
    )
}
