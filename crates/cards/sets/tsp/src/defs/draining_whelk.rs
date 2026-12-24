use crate::ids::DRAINING_WHELK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Draining Whelk: Flash
// Flying
// When this creature enters, counter target spell. Put X +1/+1 counters on this creature, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAINING_WHELK,
        "Draining Whelk",
        "{4}{U}{U}",
        &["Illusion"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::spell())],
            Effect::seq(vec![
                Effect::counter(0),
                // Rule 608.2h: the spell's mana value as it last existed.
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, counter target spell. Put X +1/+1 counters on this creature, where X is that spell's mana value."),
    )
}
