use crate::helpers::*;
use crate::ids::BEDROCK_TORTOISE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Bedrock Tortoise: During your turn, creatures you control have hexproof.
// Each creature you control with toughness greater than its power assigns combat damage equal to its toughness rather than its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEDROCK_TORTOISE,
        "Bedrock Tortoise",
        "{3}{G}",
        &["Turtle"],
        0,
        6,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: ObjectFilter::creature()
                .you_control()
                .toughness_above_power(),
        },
    ))
}
