use crate::ids::BERSERKERS_OF_BLOOD_RIDGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Berserkers of Blood Ridge: This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BERSERKERS_OF_BLOOD_RIDGE,
        "Berserkers of Blood Ridge",
        "{4}{R}",
        &["Human", "Berserker"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
