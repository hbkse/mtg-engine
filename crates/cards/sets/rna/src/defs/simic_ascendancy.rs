use crate::helpers::*;
use crate::ids::SIMIC_ASCENDANCY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
// Simic Ascendancy: {1}{G}{U}: Put a +1/+1 counter on target creature you control.
// Whenever one or more +1/+1 counters are put on a creature you control, put that many growth counters on this enchantment.
// At the beginning of your upkeep, if this enchantment has twenty or more growth counters on it, you win the game.
pub fn card() -> CardDefinition {
    let growth = || CounterKind::Named("growth".into());
    CardDefinition::enchantment(SIMIC_ASCENDANCY, "Simic Ascendancy", "{G}{U}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}{U}")],
                vec![TargetSpec::object(creatures_you_control())],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{1}{G}{U}: Put a +1/+1 counter on target creature you control."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(creatures_you_control(), CounterKind::PlusOnePlusOne, Who::Any),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: growth(),
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever one or more +1/+1 counters are put on a creature you control, put that many growth counters on this enchantment."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(growth()),
                    },
                    n: 20,
                },
                vec![],
                Effect::win_the_game(),
            )
            .with_text("At the beginning of your upkeep, if this enchantment has twenty or more growth counters on it, you win the game."),
        )
}
