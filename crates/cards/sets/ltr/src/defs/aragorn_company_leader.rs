use crate::helpers::*;
use crate::ids::ARAGORN_COMPANY_LEADER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aragorn, Company Leader: Whenever the Ring tempts you, if you chose a creature other than Aragorn as your Ring-bearer, put your choice of a counter from among first strike, vigilance, deathtouch, and lifelink on Aragorn.
// Whenever you put one or more counters on Aragorn, put one of each of those kinds of counters on up to one other target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARAGORN_COMPANY_LEADER,
        "Aragorn, Company Leader",
        "{1}{G}{W}",
        &["Human", "Ranger"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_choose_ring_bearer(ObjectFilter::creature().other()),
            vec![],
            Effect::ChoiceOf(
                ["first strike", "vigilance", "deathtouch", "lifelink"]
                    .iter()
                    .map(|kind| put_counters(Objects::This, named(kind), 1))
                    .collect(),
            ),
        )
        .with_text("Whenever the Ring tempts you, if you chose a creature other than Aragorn as your Ring-bearer, put your choice of a counter from among first strike, vigilance, deathtouch, and lifelink on Aragorn."),
    )
    .with_ability(
        Ability::triggered(
            // Rules 603.2c / 122.6: counters of several kinds put on him at
            // once are one event.
            Trigger::OneOrMoreOnEach(
                EventFilter::new(EventKind::CountersPut)
                    .by(Who::You)
                    .object(ObjectFilter::attached_self()),
            ),
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            Effect::PutCountersOfThoseKinds {
                on: Objects::Target(0),
            },
        )
        .with_text("Whenever you put one or more counters on Aragorn, put one of each of those kinds of counters on up to one other target creature."),
    )
}
