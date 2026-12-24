use crate::helpers::*;
use crate::ids::URBORG_SKELETON;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Urborg Skeleton: Kicker {3}
// {B}: Regenerate this creature.
// If this creature was kicked, it enters with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URBORG_SKELETON,
        "Urborg Skeleton",
        "{B}",
        &["Skeleton"],
        0,
        1,
    )
    .with_ability(Ability::kicker("{3}"))
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: Some(Condition::Kicked),
    }))
}
