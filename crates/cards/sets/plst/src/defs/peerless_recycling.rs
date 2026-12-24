use crate::helpers::*;
use crate::ids::PEERLESS_RECYCLING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Peerless Recycling: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a card before its other effects.)
// Return target permanent card from your graveyard to your hand. If the gift was promised, instead return two target permanent cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let permanent_cards = || permanent_card(FilterZone::Graveyard).you_own();
    CardDefinition::instant(PEERLESS_RECYCLING, "Peerless Recycling", "{1}{G}")
        .gift(Gift::Card)
        .spell(
            vec![
                TargetSpec::object(permanent_cards()).unless_gift_promised(),
                TargetSpec::object(permanent_cards())
                    .exactly(Amount::Fixed(2))
                    .if_gift_promised(),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        )
}
