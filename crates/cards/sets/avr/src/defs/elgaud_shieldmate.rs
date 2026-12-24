use crate::ids::ELGAUD_SHIELDMATE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Elgaud Shieldmate: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, both creatures have hexproof. (They can't be the targets of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELGAUD_SHIELDMATE,
        "Elgaud Shieldmate",
        "{3}{U}",
        &["Human", "Soldier"],
        2,
        3,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::Keyword(
        Keyword::Hexproof,
    )))
}
