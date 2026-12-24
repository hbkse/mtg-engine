use crate::ids::RINGSKIPPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ringskipper: Flying
// When this creature dies, clash with an opponent. If you win, return this card to its owner's hand. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RINGSKIPPER,
        "Ringskipper",
        "{1}{U}",
        &["Faerie", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::seq(vec![
                Effect::clash(),
                // Rule 400.7: only the card still in the graveyard.
                Effect::when(Condition::won_clash(), Effect::ReturnToHand(Objects::This)),
            ]),
        )
        .with_text("When this creature dies, clash with an opponent. If you win, return this card to its owner's hand."),
    )
}
