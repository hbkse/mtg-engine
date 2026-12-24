use crate::helpers::*;
use crate::ids::VIGORBLOOM_VANGUARD_SEED_SUTURE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Vigorbloom Vanguard: This creature enters prepared. Each creature you control with a +1/+1 counter on it has vigilance.
// // Seed Suture: Put a +1/+1 counter on target creature. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIGORBLOOM_VANGUARD_SEED_SUTURE,
        "Vigorbloom Vanguard",
        "{1}{G/W}",
        &["Troll", "Druid"],
        2,
        2,
    )
    .with_ability(Ability::enters_prepared())
    .with_ability(Ability::grant(
        ObjectFilter::creature()
            .you_control()
            .with_counter(CounterKind::PlusOnePlusOne),
        Vigilance,
    ))
    .with_prepare_spell(seed_suture(VIGORBLOOM_VANGUARD_SEED_SUTURE))
}
