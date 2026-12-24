use crate::helpers::*;
use crate::ids::GERT_AND_OLD_LACE_RUNAWAYS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};

// Gert and Old Lace, Runaways: Trample (This creature can deal excess combat damage to the player they're attacking.)
// When Gert and Old Lace enter, you may discard a card. If you do, search your library for a basic land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GERT_AND_OLD_LACE_RUNAWAYS,
        "Gert and Old Lace, Runaways",
        "{2}{R/G}",
        &["Human", "Dinosaur", "Hero"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(search_basic_lands(1, CardDestination::Hand))),
            otherwise: None,
        })
        .with_text("When Gert and Old Lace enter, you may discard a card. If you do, search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
    )
}
