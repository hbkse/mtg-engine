use crate::ids::HANABI_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Hanabi Blast: Hanabi Blast deals 2 damage to any target. Return Hanabi Blast to its owner's hand, then discard a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HANABI_BLAST, "Hanabi Blast", "{1}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(2, 0),
            // Rule 608.2n: it's in hand before the discard, so it may be the card.
            Effect::ReturnToHand(Objects::This),
            Effect::DiscardAtRandom {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        ]),
    )
}
