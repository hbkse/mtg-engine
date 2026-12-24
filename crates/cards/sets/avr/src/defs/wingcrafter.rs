use crate::ids::WINGCRAFTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wingcrafter: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, both creatures have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINGCRAFTER,
        "Wingcrafter",
        "{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::Keyword(
        Keyword::Flying,
    )))
}
