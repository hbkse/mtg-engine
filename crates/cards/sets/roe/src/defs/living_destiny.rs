use crate::ids::LIVING_DESTINY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Living Destiny: As an additional cost to cast this spell, reveal a creature card from your hand.
// You gain life equal to the revealed card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LIVING_DESTINY, "Living Destiny", "{3}{G}")
        .with_ability(Ability::AdditionalCost(Cost::RevealFromHand(
            ObjectFilter::card_in_hand().with_type(CardType::Creature),
        )))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::ManaValue,
                },
            },
        )
}
