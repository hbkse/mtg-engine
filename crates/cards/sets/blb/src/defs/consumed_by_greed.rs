use crate::ids::CONSUMED_BY_GREED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Consumed by Greed: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a card before its other effects.)
// Target opponent sacrifices a creature with the greatest power among creatures they control. If the gift was promised, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSUMED_BY_GREED, "Consumed by Greed", "{1}{B}{B}")
        .gift(Gift::Card)
        .spell(
            vec![
                TargetSpec::opponent(),
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(mtg_engine_core::card::CardType::Creature)
                        .you_own(),
                )
                .if_gift_promised(),
            ],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature().greatest_power_among_its_controllers(),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::GiftPromised,
                    Effect::ReturnToHand(Objects::Target(1)),
                ),
            ]),
        )
}
