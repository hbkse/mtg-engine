use crate::ids::SILVERBLADE_PALADIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Silverblade Paladin: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, both creatures have double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERBLADE_PALADIN,
        "Silverblade Paladin",
        "{1}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::Keyword(
        Keyword::DoubleStrike,
    )))
}
