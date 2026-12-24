use crate::helpers::*;
use crate::ids::SAZACAPS_BREW;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Sazacap's Brew: Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they create a tapped 1/1 blue Fish creature token before its other effects.)
// As an additional cost to cast this spell, discard a card.
// Target player draws two cards. If the gift was promised, target creature you control gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAZACAPS_BREW, "Sazacap's Brew", "{1}{R}")
        .gift(Gift::TappedFish)
        .with_ability(Ability::AdditionalCost(Cost::DiscardCard))
        .spell(
            vec![
                TargetSpec::player(),
                TargetSpec::object(creatures_you_control()).if_gift_promised(),
            ],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                Effect::when(Condition::GiftPromised, Effect::pump(1, 2, 0)),
            ]),
        )
}
