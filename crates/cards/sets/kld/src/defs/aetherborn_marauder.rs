use crate::ids::AETHERBORN_MARAUDER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Aetherborn Marauder: Flying, lifelink
// When this creature enters, move any number of +1/+1 counters from other permanents you control onto this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHERBORN_MARAUDER,
        "Aetherborn Marauder",
        "{3}{B}",
        &["Aetherborn", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Flying, Lifelink])
    .with_ability(
        Ability::when_enters(Effect::ForEachObject {
            what: Objects::Matching(
                ObjectFilter::permanent()
                    .you_control()
                    .other()
                    .with_counter(CounterKind::PlusOnePlusOne),
            ),
            // Rule 122.5: the controller chooses how many from each.
            effect: Box::new(Effect::seq(vec![
                Effect::ChooseNumber {
                    min: 0,
                    max: Some(Amount::Quantity {
                        of: Objects::Affected,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    }),
                },
                Effect::MoveCounters {
                    from: Objects::Affected,
                    to: Objects::This,
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: Some(Amount::ChosenNumber),
                },
            ])),
        })
        .with_text("When this creature enters, move any number of +1/+1 counters from other permanents you control onto this creature."),
    )
}
