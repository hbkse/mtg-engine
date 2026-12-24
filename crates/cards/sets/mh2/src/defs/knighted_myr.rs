use crate::helpers::*;
use crate::ids::KNIGHTED_MYR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Knighted Myr: {2}{W}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
// Whenever one or more +1/+1 counters are put on this creature, it gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHTED_MYR,
        "Knighted Myr",
        "{2}{W}",
        &["Myr", "Knight"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(vec![mana("{2}{W}")], vec![], Effect::adapt(1))
            .with_text("{2}{W}: Adapt 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
        )
        .with_text("Whenever one or more +1/+1 counters are put on this creature, it gains double strike until end of turn."),
    )
}
