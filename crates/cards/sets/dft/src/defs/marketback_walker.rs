use crate::helpers::*;
use crate::ids::MARKETBACK_WALKER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Marketback Walker: This creature enters with X +1/+1 counters on it.
// {4}: Put a +1/+1 counter on this creature.
// When this creature dies, draw a card for each +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKETBACK_WALKER,
        "Marketback Walker",
        "{X}{X}",
        &["Construct"],
        0,
        0,
    )
    .also_type(Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("{4}: Put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            // Rule 608.2h: the counters it had as it died.
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            },
        )
        .with_text("When this creature dies, draw a card for each +1/+1 counter on it."),
    )
}
