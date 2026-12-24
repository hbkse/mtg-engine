use crate::ids::NEARHEATH_PILGRIM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Nearheath Pilgrim: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, both creatures have lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEARHEATH_PILGRIM,
        "Nearheath Pilgrim",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::Keyword(
        Keyword::Lifelink,
    )))
}
