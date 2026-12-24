use crate::helpers::*;
use crate::ids::VORACIOUS_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voracious Hydra: Trample
// This creature enters with X +1/+1 counters on it.
// When this creature enters, choose one —
// • Double the number of +1/+1 counters on this creature.
// • This creature fights target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VORACIOUS_HYDRA, "Voracious Hydra", "{X}{G}{G}", &["Hydra"], 0, 1)
        .with_keywords(&[Trample])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
            condition: None,
        }))
        .with_ability(
            Ability::triggered_modal(
                Trigger::this_enters(),
                None,
                vec![
                    (
                        vec![],
                        Effect::DoubleCounters {
                            on: Objects::This,
                            counter: Some(CounterKind::PlusOnePlusOne),
                        },
                    ),
                    (
                        vec![TargetSpec::object(opponents_creatures())],
                        Effect::Fight {
                            a: Objects::This,
                            b: Objects::Target(0),
                        },
                    ),
                ],
                false,
            )
            .with_text("When this creature enters, choose one —\n• Double the number of +1/+1 counters on this creature.\n• This creature fights target creature you don't control."),
        )
}
