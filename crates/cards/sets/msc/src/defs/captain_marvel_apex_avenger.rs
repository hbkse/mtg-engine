use crate::ids::CAPTAIN_MARVEL_APEX_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Captain Marvel, Apex Avenger: Flying, double strike, indestructible
// Whenever you put one or more counters on another creature, if it's not a Kree, you may put the same number and kind of counters on Captain Marvel.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTAIN_MARVEL_APEX_AVENGER,
        "Captain Marvel, Apex Avenger",
        "{5}{R}{W}",
        &["Human", "Kree", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[
        Keyword::Flying,
        Keyword::DoubleStrike,
        Keyword::Indestructible,
    ])
    .with_ability(
        // Rule 603.2c: once for each creature, whatever the counters' kinds.
        Ability::triggered_if(
            Trigger::OneOrMoreOnEach(
                EventFilter::new(EventKind::CountersPut)
                    .by(Who::You)
                    .object(ObjectFilter::creature().other()),
            ),
            // Rule 603.4: checked again as the ability resolves.
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::permanent().not_subtype("Kree"),
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::PutThoseCounters { on: Objects::This }),
            },
        )
        .with_text("Whenever you put one or more counters on another creature, if it's not a Kree, you may put the same number and kind of counters on Captain Marvel."),
    )
}
