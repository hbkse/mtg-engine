use crate::helpers::*;
use crate::ids::DR_MCCOY_SURLY_SURGEON;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Dr. McCoy, Surly Surgeon: When Dr. McCoy enters, put a +1/+1 counter on another target creature you control.
// If another creature you control with a +1/+1 counter on it would be destroyed, instead remove all +1/+1 counters from it and all damage already dealt to it is healed.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DR_MCCOY_SURLY_SURGEON,
        "Dr. McCoy, Surly Surgeon",
        "{2}{W}{W}",
        &["Human", "Doctor"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            plus_counter(0),
        )
        .with_text(
            "When Dr. McCoy enters, put a +1/+1 counter on another target creature you control.",
        ),
    )
    // Rules 614.1a, 701.8: the
    // destruction is replaced, so it isn't destroyed (the damage is healed).
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Destroyed {
            what: creatures_you_control()
                .other()
                .with_counter(CounterKind::PlusOnePlusOne),
        },
        instead: Instead::Effect(Box::new(Effect::seq(vec![
            Effect::RemoveCounters {
                from: Objects::Triggering,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                },
            },
            Effect::RemoveMarkedDamage(Objects::Triggering),
        ]))),
    }))
}
