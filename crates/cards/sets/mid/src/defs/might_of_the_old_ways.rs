use crate::helpers::*;
use crate::ids::MIGHT_OF_THE_OLD_WAYS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Might of the Old Ways: Target creature gets +2/+2 until end of turn.
// Coven — Then if you control three or more creatures with different powers, draw a card.
pub fn card() -> CardDefinition {
    let coven = || Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::DistinctPowers,
        },
        n: 3,
    };
    CardDefinition::instant(MIGHT_OF_THE_OLD_WAYS, "Might of the Old Ways", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(coven(), Effect::draw(1)),
        ]),
    )
}
