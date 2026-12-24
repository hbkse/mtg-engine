use crate::ids::DISASTER_RADIUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Disaster Radius: As an additional cost to cast this spell, reveal a creature card from your hand.
// Disaster Radius deals X damage to each creature your opponents control, where X is the revealed card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISASTER_RADIUS, "Disaster Radius", "{5}{R}{R}")
        .with_ability(Ability::AdditionalCost(Cost::RevealFromHand(
            ObjectFilter::card_in_hand().with_type(CardType::Creature),
        )))
        .spell(
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().opponent_controls()),
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::ManaValue,
                },
            },
        )
}
