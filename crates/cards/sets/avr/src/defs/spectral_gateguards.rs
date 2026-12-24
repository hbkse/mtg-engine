use crate::ids::SPECTRAL_GATEGUARDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Spectral Gateguards: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, both creatures have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_GATEGUARDS,
        "Spectral Gateguards",
        "{4}{W}",
        &["Spirit", "Soldier"],
        2,
        5,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_have(Ability::Keyword(
        Keyword::Vigilance,
    )))
}
