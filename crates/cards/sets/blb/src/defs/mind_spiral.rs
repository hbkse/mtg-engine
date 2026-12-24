use crate::helpers::*;
use crate::ids::MIND_SPIRAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Mind Spiral: Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they create a tapped 1/1 blue Fish creature token before its other effects.)
// Target player draws three cards. If the gift was promised, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_SPIRAL, "Mind Spiral", "{4}{U}")
        .gift(Gift::TappedFish)
        .spell(
            vec![
                TargetSpec::player(),
                TargetSpec::object(opponents_creature()).if_gift_promised(),
            ],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(3),
                },
                Effect::when(Condition::GiftPromised, tap_and_stun(Objects::Target(1))),
            ]),
        )
}
