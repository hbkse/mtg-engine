use crate::ids::IRON_APPRENTICE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iron Apprentice: This creature enters with a +1/+1 counter on it.
// When this creature dies, if it had counters on it, put those counters on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_APPRENTICE,
        "Iron Apprentice",
        "{1}",
        &["Construct"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_dies(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_any_counter(),
            },
            vec![TargetSpec::creature().you_control()],
            Effect::PutItsCounters {
                from: Objects::This,
                on: Objects::Target(0),
            },
        )
        .with_text("When this creature dies, if it had counters on it, put those counters on target creature you control."),
    )
}
