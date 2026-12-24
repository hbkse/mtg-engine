use crate::ids::PHYLACTERY_LICH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Phylactery Lich: Indestructible
// As this creature enters, put a phylactery counter on an artifact you control.
// When you control no permanents with phylactery counters on them, sacrifice this creature.
pub fn card() -> CardDefinition {
    let phylactery = CounterKind::Named("phylactery".into());
    CardDefinition::creature(
        PHYLACTERY_LICH,
        "Phylactery Lich",
        "{B}{B}{B}",
        &["Zombie"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Indestructible])
    // Rule 614.1c: an artifact is chosen and gets the counter as it enters.
    .with_ability(Ability::as_enters_choose_object(
        ObjectFilter::permanent()
            .you_control()
            .with_type(CardType::Artifact),
        Some(Effect::PutCounters {
            on: Objects::named("chosen"),
            counter: phylactery.clone(),
            count: Amount::Fixed(1),
        }),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent()
                            .you_control()
                            .with_counter(phylactery),
                    ),
                    what: Aggregate::Count,
                },
                n: 1,
            }))),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text(
            "When you control no permanents with phylactery counters on them, sacrifice this creature.",
        ),
    )
}
