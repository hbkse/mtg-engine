use crate::ids::SCROUNGING_BANDAR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scrounging Bandar: This creature enters with two +1/+1 counters on it.
// At the beginning of your upkeep, you may move any number of +1/+1 counters from this creature onto another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCROUNGING_BANDAR,
        "Scrounging Bandar",
        "{1}{G}",
        &["Cat", "Monkey"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(ObjectFilter::creature().other())],
            // Rules 122.5, 608.2d: moving none is declining.
            Effect::seq(vec![
                Effect::ChooseNumber {
                    min: 0,
                    max: Some(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                    }),
                },
                Effect::MoveCounters {
                    from: Objects::This,
                    to: Objects::Target(0),
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: Some(Amount::ChosenNumber),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, you may move any number of +1/+1 counters from this creature onto another target creature."),
    )
}
