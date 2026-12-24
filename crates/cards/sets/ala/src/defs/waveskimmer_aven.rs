use crate::ids::WAVESKIMMER_AVEN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Waveskimmer Aven: Flying
// Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAVESKIMMER_AVEN,
        "Waveskimmer Aven",
        "{2}{G}{W}{U}",
        &["Bird", "Soldier"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::exalted())
}
