use crate::helpers::*;
use crate::ids::EBON_PRAETOR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Ebon Praetor: First strike, trample
// At the beginning of your upkeep, put a -2/-2 counter on this creature.
// Sacrifice a creature: Remove a -2/-2 counter from this creature. If the sacrificed creature was a Thrull, put a +1/+0 counter on this creature. Activate only during your upkeep and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EBON_PRAETOR,
        "Ebon Praetor",
        "{4}{B}{B}",
        &["Avatar", "Praetor"],
        5,
        5,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            put_counters(Objects::This, CounterKind::power_toughness(-2, -2), 1),
        )
        .with_text("At the beginning of your upkeep, put a -2/-2 counter on this creature."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            ..ActivatedAbility::new(
                vec![Cost::SacrificeMatching(creatures_you_control())],
                vec![],
                Effect::seq(vec![
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: CounterKind::power_toughness(-2, -2),
                        count: Amount::Fixed(1),
                    },
                    Effect::when(
                        Condition::Matches {
                            what: Objects::PermanentsPaidForCost,
                            filter: ObjectFilter::in_zone(FilterZone::Any).subtype("Thrull"),
                        },
                        put_counters(Objects::This, CounterKind::power_toughness(1, 0), 1),
                    ),
                ]),
            )
        })
        .with_text("Sacrifice a creature: Remove a -2/-2 counter from this creature. If the sacrificed creature was a Thrull, put a +1/+0 counter on this creature. Activate only during your upkeep and only once each turn."),
    )
}
