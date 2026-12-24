use crate::helpers::*;
use crate::ids::MYR_PROTOTYPE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Myr Prototype: At the beginning of your upkeep, put a +1/+1 counter on this creature.
// This creature can't attack or block unless you pay {1} for each +1/+1 counter on it.
pub fn card() -> CardDefinition {
    let plus_ones = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
    };
    CardDefinition::creature(MYR_PROTOTYPE, "Myr Prototype", "{5}", &["Myr"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
            )
            .with_text("At the beginning of your upkeep, put a +1/+1 counter on this creature."),
        )
        .with_ability(Ability::Static(
            StaticAbility::cost_to_attack(ObjectFilter::attached_self(), Who::Any, cost("{X}"))
                .or_planeswalkers()
                .with_x_is(plus_ones()),
        ))
        .with_ability(Ability::Static(
            StaticAbility::cost_to_block(ObjectFilter::attached_self(), cost("{X}"))
                .with_x_is(plus_ones()),
        ))
}
