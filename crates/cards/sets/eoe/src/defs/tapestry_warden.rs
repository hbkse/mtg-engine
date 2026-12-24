use crate::ids::TAPESTRY_WARDEN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Tapestry Warden: Vigilance
// Each creature you control with toughness greater than its power assigns combat damage equal to its toughness rather than its power.
// Each creature you control with toughness greater than its power stations permanents using its toughness rather than its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAPESTRY_WARDEN,
        "Tapestry Warden",
        "{3}{G}",
        &["Robot", "Soldier"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: ObjectFilter::creature()
                .you_control()
                .toughness_above_power(),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::stations_using_toughness(
        ObjectFilter::creature()
            .you_control()
            .toughness_above_power(),
    )))
}
