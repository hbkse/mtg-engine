use crate::ids::BLOODROCK_CYCLOPS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bloodrock Cyclops: This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODROCK_CYCLOPS,
        "Bloodrock Cyclops",
        "{2}{R}",
        &["Cyclops"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
