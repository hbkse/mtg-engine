use crate::ids::PHYREXIAN_DEVOURER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Devourer: When this creature's power is 7 or greater, sacrifice it.
// Exile the top card of your library: Put X +1/+1 counters on this creature, where X is the exiled card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_DEVOURER,
        "Phyrexian Devourer",
        "{6}",
        &["Phyrexian", "Construct"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().min_power(7),
            }),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When this creature's power is 7 or greater, sacrifice it."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::ExileTopOfLibrary(1)],
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalManaValue,
                },
            },
        )
        .with_text("Exile the top card of your library: Put X +1/+1 counters on this creature, where X is the exiled card's mana value."),
    )
}
