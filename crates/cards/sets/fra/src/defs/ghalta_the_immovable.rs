use crate::helpers::*;
use crate::ids::GHALTA_THE_IMMOVABLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};

// Ghalta the Immovable: This spell costs {X} less to cast, where X is the greatest toughness among creatures you control.
// Creatures you control can attack as though they didn't have defender.
// Each creature you control with toughness greater than its power assigns combat damage equal to its toughness rather than its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHALTA_THE_IMMOVABLE,
        "Ghalta the Immovable",
        "{8}{W}",
        &["Elder", "Dinosaur"],
        0,
        7,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(Amount::Aggregate {
        over: Objects::Matching(creatures_you_control()),
        what: Aggregate::GreatestToughness,
    }))
    .with_ability(Ability::Static(StaticAbility::AttackAsThoughNoDefender {
        filter: creatures_you_control(),
    }))
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: creatures_you_control().toughness_above_power(),
        },
    ))
}
