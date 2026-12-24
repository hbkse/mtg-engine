use crate::ids::TEFERIS_TIME_TWIST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Teferi's Time Twist: Exile target permanent you control. Return that card to the battlefield under its owner's control at the beginning of the next end step. If it enters as a creature, it enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEFERIS_TIME_TWIST, "Teferi's Time Twist", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            // Rule 603.7c: the delayed ability refers to the card just exiled.
            Effect::delayed(
                DelayedAt::NextEndStep,
                Effect::seq(vec![
                    // Rules 614.1c / 614.12: judged as it enters.
                    Effect::EntersWithCounters {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::creature(),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            ),
        ]),
    )
}
