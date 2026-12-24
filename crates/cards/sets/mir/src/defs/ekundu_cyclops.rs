use crate::ids::EKUNDU_CYCLOPS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ekundu Cyclops: If a creature you control attacks, this creature also attacks if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EKUNDU_CYCLOPS,
        "Ekundu Cyclops",
        "{3}{R}",
        &["Cyclops"],
        3,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksIfAbleIfAnyAttacks(ObjectFilter::creature().you_control()),
    }))
}
