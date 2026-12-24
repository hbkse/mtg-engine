use crate::helpers::*;
use crate::ids::PATH_OF_BRAVERY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Path of Bravery: As long as your life total is greater than or equal to your starting life total, creatures you control get +1/+1.
// Whenever one or more creatures you control attack, you gain life equal to the number of attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PATH_OF_BRAVERY, "Path of Bravery", "{2}{W}")
        .with_ability(Ability::as_long_as(
            // Rule 103.4: the starting life total.
            Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    Box::new(Amount::StartingLife),
                ),
                n: 0,
            },
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(ObjectFilter::creature().attacking()),
                },
            )
            .with_text("Whenever one or more creatures you control attack, you gain life equal to the number of attacking creatures."),
        )
}
