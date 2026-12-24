use crate::helpers::*;
use crate::ids::KONSTRARI_IMPROVISER_SOUL_TETHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Konstrari Improviser: This creature enters prepared.
// // Soul Tether: Create a Heartwood token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KONSTRARI_IMPROVISER_SOUL_TETHER,
        "Konstrari Improviser",
        "{1}{R/G}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(soul_tether(KONSTRARI_IMPROVISER_SOUL_TETHER))
}
