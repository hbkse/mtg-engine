use crate::ids::INTO_THE_FLOOD_MAW;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Into the Flood Maw: Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they create a tapped 1/1 blue Fish creature token before its other effects.)
// Return target creature an opponent controls to its owner's hand. If the gift was promised, instead return target nonland permanent an opponent controls to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTO_THE_FLOOD_MAW, "Into the Flood Maw", "{U}")
        .gift(Gift::TappedFish)
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::creature().opponent_controls())
                    .unless_gift_promised(),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .not_type(CardType::Land)
                        .opponent_controls(),
                )
                .if_gift_promised(),
            ],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
