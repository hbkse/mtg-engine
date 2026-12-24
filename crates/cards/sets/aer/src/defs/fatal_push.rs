use crate::helpers::*;
use crate::ids::FATAL_PUSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fatal Push: Destroy target creature if it has mana value 2 or less.
// Revolt — Destroy that creature if it has mana value 4 or less instead if a permanent left the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    // Revolt (rule 207.2c): the greatest mana value it destroys.
    let max = Amount::IfElse {
        condition: Box::new(revolt()),
        then: Box::new(Amount::Fixed(4)),
        otherwise: Box::new(Amount::Fixed(2)),
    };
    CardDefinition::instant(FATAL_PUSH, "Fatal Push", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::creature().max_mana_value_amount(max),
            },
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
