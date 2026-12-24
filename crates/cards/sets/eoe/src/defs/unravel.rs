use crate::helpers::*;
use crate::ids::UNRAVEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Unravel: Counter target spell. If the amount of mana spent to cast that spell was less than its mana value, you draw a card.
pub fn card() -> CardDefinition {
    // Judged before the spell leaves the stack (rule 601.2h: the mana
    // spent to cast it).
    let spent_less = Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::Quantity {
                of: Objects::Target(0),
                what: Quantity::ManaValue,
            }),
            Box::new(mana_spent_on(Objects::Target(0))),
        ),
        n: 1,
    };
    CardDefinition::instant(UNRAVEL, "Unravel", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::if_else(
            spent_less,
            Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
            Effect::counter(0),
        ),
    )
}
