use crate::helpers::*;
use crate::ids::SLICKSHOT_VAULT_BUSTER;
use mtg_engine_core::ability::{Keyword::Vigilance, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Slickshot Vault-Buster: Vigilance
// This creature gets +2/+0 as long as you've committed a crime this turn. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLICKSHOT_VAULT_BUSTER,
        "Slickshot Vault-Buster",
        "{2}{U}",
        &["Human", "Rogue"],
        1,
        4,
    )
    .with_keywords(&[Vigilance])
    // Rule 700.13.
    .with_ability(self_static(
        committed_crime_this_turn(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
