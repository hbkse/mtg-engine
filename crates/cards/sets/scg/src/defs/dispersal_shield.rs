use crate::helpers::*;
use crate::ids::DISPERSAL_SHIELD;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dispersal Shield: Counter target spell if its mana value is less than or equal to the greatest mana value among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISPERSAL_SHIELD, "Dispersal Shield", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::when(
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    }),
                    Box::new(greatest_mana_value()),
                ),
                n: 1,
            })),
            Effect::counter(0),
        ),
    )
}
