use crate::helpers::*;
use crate::ids::SALT_ROAD_AMBUSHERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;

// Salt Road Ambushers: Whenever another permanent you control is turned face up, if it's a creature, put two +1/+1 counters on it.
// Megamorph {3}{G}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SALT_ROAD_AMBUSHERS, "Salt Road Ambushers", "{3}{G}", &["Dog", "Warrior"], 3, 3)
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(creatures_you_control().other())),
            vec![],
            Effect::PutCounters { on: Objects::Triggering, counter: CounterKind::PlusOnePlusOne, count: Amount::Fixed(2) },
        )
        .with_text("Whenever another permanent you control is turned face up, if it's a creature, put two +1/+1 counters on it."),
    )
    .with_ability(Ability::megamorph("{3}{G}{G}"))
}
