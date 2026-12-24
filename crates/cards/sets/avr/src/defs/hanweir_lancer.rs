use crate::ids::HANWEIR_LANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Hanweir Lancer: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, both creatures have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HANWEIR_LANCER,
        "Hanweir Lancer",
        "{2}{R}",
        &["Human", "Knight"],
        2,
        2,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::Keyword(
        Keyword::FirstStrike,
    )))
}
