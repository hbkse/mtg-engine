use crate::helpers::*;
use crate::ids::IGNORANT_BLISS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ignorant Bliss: Exile all cards from your hand face down. At the beginning of the next end step, return those cards to your hand, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IGNORANT_BLISS, "Ignorant Bliss", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ExileFaceDown(Objects::Matching(
                ObjectFilter::card_in_hand().you_control(),
            ))
            .named("exiled"),
            // Rule 603.7c: the cards exiled now.
            at_next_end_step(Effect::seq(vec![
                Effect::ReturnToHand(Objects::named("exiled")),
                Effect::draw(1),
            ])),
        ]),
    )
}
