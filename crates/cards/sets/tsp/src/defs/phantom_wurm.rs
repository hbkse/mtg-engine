use crate::ids::PHANTOM_WURM;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Phantom Wurm: This creature enters with four +1/+1 counters on it.
// If damage would be dealt to this creature, prevent that damage. Remove a +1/+1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_WURM,
        "Phantom Wurm",
        "{4}{G}{G}",
        &["Wurm", "Spirit"],
        2,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    // Rules 615.1a / 615.5.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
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
