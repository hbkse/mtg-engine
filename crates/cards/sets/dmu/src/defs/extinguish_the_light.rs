use crate::helpers::*;
use crate::ids::EXTINGUISH_THE_LIGHT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Extinguish the Light: Destroy target creature or planeswalker. If its mana value was 3 or less, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXTINGUISH_THE_LIGHT, "Extinguish the Light", "{2}{B}{B}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 608.2h: its mana value as it last existed.
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                    n: 4,
                })),
                Effect::gain_life(3),
            ),
        ]),
    )
}
