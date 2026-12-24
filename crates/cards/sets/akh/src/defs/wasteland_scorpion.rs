use crate::ids::WASTELAND_SCORPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Wasteland Scorpion: Deathtouch
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WASTELAND_SCORPION,
        "Wasteland Scorpion",
        "{2}{B}",
        &["Scorpion"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::cycling("{2}"))
}
