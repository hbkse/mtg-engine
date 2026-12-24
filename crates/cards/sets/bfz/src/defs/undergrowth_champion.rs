use crate::helpers::*;
use crate::ids::UNDERGROWTH_CHAMPION;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Undergrowth Champion: If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that damage and remove a +1/+1 counter from this creature.
// Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERGROWTH_CHAMPION,
        "Undergrowth Champion",
        "{1}{G}{G}",
        &["Elemental"],
        2,
        2,
    )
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
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::plus_one_counters_on_self(1)).with_text(
            "Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
