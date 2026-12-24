use crate::ids::OATHSWORN_KNIGHT;
use mtg_engine_core::ability::{Ability, PreventionAmount, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Oathsworn Knight: This creature enters with four +1/+1 counters on it.
// This creature attacks each combat if able.
// If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that damage and remove a +1/+1 counter from it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OATHSWORN_KNIGHT,
        "Oathsworn Knight",
        "{1}{B}{B}",
        &["Human", "Knight"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    // Rules 615.1a / 615.5.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne)),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::RemoveCounters {
            from: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
        })),
    }))
}
