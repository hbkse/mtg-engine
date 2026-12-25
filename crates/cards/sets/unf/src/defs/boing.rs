use crate::helpers::*;
use crate::ids::BOING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Boing!: Return target creature to its owner's hand, then roll a six-sided die. If the result is 3 or less, scry a number of cards equal to the result.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOING, "Boing!", "{1}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::roll_die(6, vec![]).named("result"),
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::named("result"),
                    n: 4,
                })),
                Effect::scry(Amount::named("result")),
            ),
        ]),
    )
}
