use crate::ids::WINGED_SHEPHERD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Winged Shepherd: Flying, vigilance
// Cycling {W} ({W}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINGED_SHEPHERD,
        "Winged Shepherd",
        "{5}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::cycling("{W}"))
}
