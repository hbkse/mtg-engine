use crate::ids::REVIVE_THE_FALLEN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Revive the Fallen: Return target creature card from a graveyard to its owner's hand. Clash with an opponent. If you win, return Revive the Fallen to its owner's hand. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVIVE_THE_FALLEN, "Revive the Fallen", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::clash(),
            // Rule 608.2n: with a won clash the spell goes to its owner's
            // hand as it resolves, never to the graveyard.
            Effect::when(Condition::won_clash(), Effect::ReturnToHand(Objects::This)),
        ]),
    )
}
