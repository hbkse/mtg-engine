use crate::ids::INDUCE_DESPAIR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Induce Despair: As an additional cost to cast this spell, reveal a creature card from your hand.
// Target creature gets -X/-X until end of turn, where X is the revealed card's mana value.
pub fn card() -> CardDefinition {
    {
        let x = || {
            Amount::Scaled(
                Box::new(Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalManaValue,
                }),
                -1,
            )
        };
        CardDefinition::instant(INDUCE_DESPAIR, "Induce Despair", "{2}{B}")
            .with_ability(Ability::AdditionalCost(
                mtg_engine_core::ability::Cost::RevealFromHand(
                    ObjectFilter::card_in_hand()
                        .with_type(mtg_engine_core::card::CardType::Creature),
                ),
            ))
            .spell(
                vec![TargetSpec::creature()],
                Effect::Pump {
                    what: Objects::Target(0),
                    power: x(),
                    toughness: x(),
                },
            )
    }
}
