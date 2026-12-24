use crate::helpers::*;
use crate::ids::COMFORTING_COUNSEL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Comforting Counsel: Whenever you gain life, put a growth counter on this enchantment.
// As long as there are five or more growth counters on this enchantment, creatures you control get +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COMFORTING_COUNSEL, "Comforting Counsel", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::Named("growth".to_string()),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you gain life, put a growth counter on this enchantment."),
        )
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::Named("growth".to_string())),
                },
                n: 5,
            },
            StaticAbility::ModifyPowerToughness {
                filter: creatures_you_control(),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
        ))
}
