use crate::helpers::*;
use crate::ids::MISTY_KNIGHT_HERO_FOR_HIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Misty Knight, Hero for Hire: {2}, {T}, Discard a card: Draw a card for each card you've discarded this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTY_KNIGHT_HERO_FOR_HIRE,
        "Misty Knight, Hero for Hire",
        "{1}{R}",
        &["Human", "Detective", "Hero"],
        3,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::cards_discarded_this_turn(),
            },
        )
        .with_text(
            "{2}, {T}, Discard a card: Draw a card for each card you've discarded this turn.",
        ),
    )
}
