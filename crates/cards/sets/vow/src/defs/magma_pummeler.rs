use crate::ids::MAGMA_PUMMELER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Magma Pummeler: This creature enters with X +1/+1 counters on it.
// If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that damage and remove that many +1/+1 counters from it. When one or more counters are removed from this creature this way, it deals that much damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGMA_PUMMELER,
        "Magma Pummeler",
        "{X}{R}{R}",
        &["Elemental"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::X,
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne)),
        to_player: None,
        from: None,
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::seq(vec![
            // Rule 122.1: as many as it has, up to the damage prevented.
            Effect::SetX(Amount::Min(vec![
                Amount::EventAmount,
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            ])),
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::X,
            },
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::any_target()],
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                }),
            },
        ]))),
    }))
}
