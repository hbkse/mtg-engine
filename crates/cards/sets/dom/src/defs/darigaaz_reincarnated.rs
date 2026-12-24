use crate::helpers::*;
use crate::ids::DARIGAAZ_REINCARNATED;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};
use mtg_engine_core::turn::Step;

// Darigaaz Reincarnated: Flying, trample, haste
// If Darigaaz would die, instead exile it with three egg counters on it.
// At the beginning of your upkeep, if this card is exiled with an egg counter on it, remove an egg counter from it. Then if this card has no egg counters on it, return it to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARIGAAZ_REINCARNATED,
        "Darigaaz Reincarnated",
        "{4}{B}{R}{G}",
        &["Dragon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample, Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::attached_self(),
        },
        instead: Instead::ExileWithCounters(vec![(named("egg"), 3)]),
    }))
    .with_ability(
        // Rules 113.6b / 603.4: it functions in exile; 113.6m: it moves
        // the card out of exile.
        Ability::triggered_in_exile(
            Trigger::step_begins(Step::Upkeep, Who::You),
            Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::in_zone(FilterZone::Exile).with_counter(named("egg")),
            }),
            vec![],
            Effect::seq(vec![
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: named("egg"),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::in_zone(FilterZone::Exile)
                            .with(Predicate::Not(Box::new(Predicate::Counter(named("egg"))))),
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, if this card is exiled with an egg counter on it, remove an egg counter from it. Then if this card has no egg counters on it, return it to the battlefield."),
    )
}
