use crate::helpers::*;
use crate::ids::BLISTERGRUB;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Blistergrub: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// When this creature dies, each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLISTERGRUB,
        "Blistergrub",
        "{2}{B}",
        &["Phyrexian", "Horror"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(
        Ability::when_dies(lose(2, PlayerRef::EachOpponent))
            .with_text("When this creature dies, each opponent loses 2 life."),
    )
}
