use crate::helpers::*;
use crate::ids::BLOOD_TYRANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;

// Blood Tyrant: Flying, trample
// At the beginning of your upkeep, each player loses 1 life. Put a +1/+1 counter on this creature for each 1 life lost this way.
// Whenever a player loses the game, put five +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_TYRANT,
        "Blood Tyrant",
        "{4}{U}{B}{R}",
        &["Vampire"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                lose(1, PlayerRef::EachPlayerStartingWithYou).named("life"),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::named("life"),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, each player loses 1 life. Put a +1/+1 counter on this creature for each 1 life lost this way."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::PlayerLost)),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 5),
        )
        .with_text("Whenever a player loses the game, put five +1/+1 counters on this creature."),
    )
}
