use crate::ids::CHARGE_OF_THE_FOREVER_BEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Charge of the Forever-Beast: As an additional cost to cast this spell, reveal a creature card from your hand.
// Charge of the Forever-Beast deals damage to target creature or planeswalker equal to the revealed card's power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        CHARGE_OF_THE_FOREVER_BEAST,
        "Charge of the Forever-Beast",
        "{2}{G}",
    )
    .with_ability(Ability::AdditionalCost(Cost::RevealFromHand(
        ObjectFilter::card_in_hand().with_type(CardType::Creature),
    )))
    .spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Target(0),
            amount: Amount::Aggregate {
                over: Objects::PaidForCost,
                what: Aggregate::TotalPower,
            },
        },
    )
}
