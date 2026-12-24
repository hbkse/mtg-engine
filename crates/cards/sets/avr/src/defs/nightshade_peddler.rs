use crate::ids::NIGHTSHADE_PEDDLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Nightshade Peddler: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, both creatures have deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTSHADE_PEDDLER,
        "Nightshade Peddler",
        "{1}{G}",
        &["Human", "Druid"],
        1,
        1,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::Keyword(
        Keyword::Deathtouch,
    )))
}
