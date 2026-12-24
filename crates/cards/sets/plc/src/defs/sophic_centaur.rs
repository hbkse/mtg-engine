use crate::helpers::*;
use crate::ids::SOPHIC_CENTAUR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sophic Centaur: {2}{G}{G}, {T}, Discard a card: You gain 2 life for each card in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOPHIC_CENTAUR,
        "Sophic Centaur",
        "{3}{G}",
        &["Centaur", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}{G}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            // Counted as it resolves, after the discard (rule 608.2h).
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: mtg_engine_core::effect::Amount::Scaled(
                    Box::new(count(ObjectFilter::card_in_hand().you_own())),
                    2,
                ),
            },
        )
        .with_text("{2}{G}{G}, {T}, Discard a card: You gain 2 life for each card in your hand."),
    )
}
