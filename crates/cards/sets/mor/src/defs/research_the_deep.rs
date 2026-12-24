use crate::ids::RESEARCH_THE_DEEP;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Research the Deep: Draw a card. Clash with an opponent. If you win, return Research the Deep to its owner's hand. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESEARCH_THE_DEEP, "Research the Deep", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(1),
            Effect::clash(),
            // Rule 608.2n: with a won clash the spell goes to its owner's
            // hand as it resolves, never to the graveyard.
            Effect::when(Condition::won_clash(), Effect::ReturnToHand(Objects::This)),
        ]),
    )
}
