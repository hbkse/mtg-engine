use crate::ids::GEIST_TRAPPERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Geist Trappers: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, both creatures have reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEIST_TRAPPERS,
        "Geist Trappers",
        "{4}{G}",
        &["Human", "Warrior"],
        3,
        5,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::Keyword(
        Keyword::Reach,
    )))
}
