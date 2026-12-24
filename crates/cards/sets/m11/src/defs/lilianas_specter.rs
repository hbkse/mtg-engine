use crate::helpers::*;
use crate::ids::LILIANAS_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Liliana's Specter: Flying
// When this creature enters, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILIANAS_SPECTER,
        "Liliana's Specter",
        "{1}{B}{B}",
        &["Specter"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(discard_for(1, PlayerRef::EachOpponent))
            .with_text("When this creature enters, each opponent discards a card."),
    )
}
