use crate::ids::KID_LOKI;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Kid Loki: Each creature you control that you've put one or more +1/+1 counters on this turn has hexproof.
// Whenever you draw your second card each turn, put a +1/+1 counter on Kid Loki.
pub fn card() -> CardDefinition {
    let countered_by_you = EventFilter::new(EventKind::CountersPut)
        .by(Who::You)
        .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne));
    CardDefinition::creature(
        KID_LOKI,
        "Kid Loki",
        "{U}",
        &["God", "Hero", "Villain"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::creature()
            .you_control()
            .events_this_turn(countered_by_you, EventRole::Object),
        Hexproof,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever you draw your second card each turn, put a +1/+1 counter on Kid Loki.",
        ),
    )
}
