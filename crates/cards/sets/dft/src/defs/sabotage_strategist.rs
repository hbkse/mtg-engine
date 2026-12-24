use crate::helpers::*;
use crate::ids::SABOTAGE_STRATEGIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Sabotage Strategist: Flying, vigilance
// Whenever one or more creatures attack you, those creatures get -1/-0 until end of turn.
// Exhaust — {5}{U}{U}: Put three +1/+1 counters on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SABOTAGE_STRATEGIST,
        "Sabotage Strategist",
        "{2}{U}{U}",
        &["Vedalken", "Ranger"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        // Rule 603.2c: the creatures that attacked you are "those creatures"
        // (`Objects::named("them")` of a "one or more" trigger).
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::creature().attacking_player(ControllerFilter::You)),
            ),
            vec![],
            Effect::Pump {
                what: Objects::named("them"),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever one or more creatures attack you, those creatures get -1/-0 until end of turn."),
    )
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{5}{U}{U}"))],
            vec![],
            Effect::plus_one_counters_on_self(3),
            false,
        )
        .with_text("Exhaust — {5}{U}{U}: Put three +1/+1 counters on this creature."),
    )
}
