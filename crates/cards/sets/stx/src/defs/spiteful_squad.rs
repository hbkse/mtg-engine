use crate::ids::SPITEFUL_SQUAD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spiteful Squad: Deathtouch
// This creature enters with two +1/+1 counters on it.
// When this creature dies, put its counters on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITEFUL_SQUAD,
        "Spiteful Squad",
        "{2}{W}{B}",
        &["Human", "Warlock"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature().you_control()],
            Effect::PutItsCounters {
                from: Objects::This,
                on: Objects::Target(0),
            },
        )
        .with_text("When this creature dies, put its counters on target creature you control."),
    )
}
