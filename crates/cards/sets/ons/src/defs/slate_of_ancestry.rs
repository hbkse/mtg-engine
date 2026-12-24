use crate::helpers::*;
use crate::ids::SLATE_OF_ANCESTRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Slate of Ancestry: {4}, {T}, Discard your hand: Draw a card for each
// creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SLATE_OF_ANCESTRY, "Slate of Ancestry", "{4}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap, Cost::DiscardHand],
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(creatures_you_control()),
            },
        )
        .with_text("{4}, {T}, Discard your hand: Draw a card for each creature you control."),
    )
}
