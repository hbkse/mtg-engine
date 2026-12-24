use crate::ids::COSTUME_CLOSET;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Costume Closet: This artifact enters with two +1/+1 counters on it.
// {T}: Move a +1/+1 counter from this artifact onto target creature you control. Activate only as a sorcery.
// Whenever a modified creature you control leaves the battlefield, put a +1/+1 counter on this artifact. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COSTUME_CLOSET, "Costume Closet", "{1}{W}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            condition: None,
        }))
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                Effect::MoveCounters {
                    from: Objects::This,
                    to: Objects::Target(0),
                    counter: Some(CounterKind::PlusOnePlusOne),
                    count: Some(Amount::Fixed(1)),
                },
            )
            .with_text("{T}: Move a +1/+1 counter from this artifact onto target creature you control. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(
                    ObjectFilter::creature().you_control().modified(true),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a modified creature you control leaves the battlefield, put a +1/+1 counter on this artifact."),
        )
}
