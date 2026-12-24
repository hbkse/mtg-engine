use crate::ids::TITANS_PRESENCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Titan's Presence: As an additional cost to cast this spell, reveal a colorless creature card from your hand.
// Exile target creature if its power is less than or equal to the revealed card's power.
pub fn card() -> CardDefinition {
    let colorless_creature_card = || {
        ObjectFilter::card_in_hand()
            .with_type(CardType::Creature)
            .with(Predicate::ColorCount {
                min: None,
                max: Some(0),
            })
    };
    CardDefinition::instant(TITANS_PRESENCE, "Titan's Presence", "{3}")
        .with_ability(Ability::AdditionalCost(Cost::RevealFromHand(
            colorless_creature_card(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            // The revealed card's power minus the target's is at least 0.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::Aggregate {
                            over: Objects::PaidForCost,
                            what: Aggregate::TotalPower,
                        }),
                        Box::new(Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        }),
                    ),
                    n: 0,
                },
                Effect::exile(Objects::Target(0)),
            ),
        )
}
