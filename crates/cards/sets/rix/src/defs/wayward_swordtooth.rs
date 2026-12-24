use crate::ids::WAYWARD_SWORDTOOTH;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Wayward Swordtooth: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// You may play an additional land on each of your turns.
// This creature can't attack or block unless you have the city's blessing.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAYWARD_SWORDTOOTH,
        "Wayward Swordtooth",
        "{2}{G}",
        &["Dinosaur"],
        5,
        5,
    )
    .with_ability(Ability::ascend())
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::citys_blessing())),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
}
