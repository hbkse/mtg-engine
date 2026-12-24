use crate::ids::PATHBREAKER_WURM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Pathbreaker Wurm: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, both creatures have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATHBREAKER_WURM,
        "Pathbreaker Wurm",
        "{4}{G}{G}",
        &["Wurm"],
        6,
        4,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::Keyword(
        Keyword::Trample,
    )))
}
