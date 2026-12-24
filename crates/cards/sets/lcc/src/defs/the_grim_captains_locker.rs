use crate::helpers::*;
use crate::ids::THE_GRIM_CAPTAINS_LOCKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// The Grim Captain's Locker: {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// {T}: Until end of turn, each creature card in your graveyard gains "Escape—{3}{B}, Exile four other cards from your graveyard." (You may cast a card with escape from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        THE_GRIM_CAPTAINS_LOCKER,
        "The Grim Captain's Locker",
        "{3}{B}",
    )
    .legendary()
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::surveil(1))
            .with_text("{T}: Surveil 1."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            // Rules 611.2c / 702.138a: the cards there now.
            Effect::gain_ability(
                Objects::Matching(creature_card_in_your_graveyard()),
                Ability::escape("{3}{B}", 4),
            ),
        )
        .with_text("{T}: Until end of turn, each creature card in your graveyard gains \"Escape—{3}{B}, Exile four other cards from your graveyard.\""),
    )
}
