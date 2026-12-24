use crate::ids::COSMOS_CHARGER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Cosmos Charger: Flash
// Flying
// Foretelling cards from your hand costs {1} less and can be done on any player's turn.
// Foretell {2}{U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COSMOS_CHARGER,
        "Cosmos Charger",
        "{3}{U}",
        &["Horse", "Spirit"],
        3,
        3,
    )
    .with_keywords(&[Flash, Flying])
    // Rules 702.143a / 118.7a: for its controller's foretelling.
    .with_ability(Ability::Static(StaticAbility::Foretelling {
        costs_less: 1,
        any_turn: true,
        first_free: false,
    }))
    .with_ability(Ability::foretell("{2}{U}"))
}
