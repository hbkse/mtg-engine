use crate::ids::TITANS_REVENGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Titan's Revenge: Titan's Revenge deals X damage to any target. Clash with an opponent. If you win, return Titan's Revenge to its owner's hand. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TITANS_REVENGE, "Titan's Revenge", "{X}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::clash(),
            // Rule 608.2n: with a won clash the spell goes to its owner's
            // hand as it resolves, never to the graveyard.
            Effect::when(Condition::won_clash(), Effect::ReturnToHand(Objects::This)),
        ]),
    )
}
