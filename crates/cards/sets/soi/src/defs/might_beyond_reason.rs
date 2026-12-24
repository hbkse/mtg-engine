use crate::helpers::*;
use crate::ids::MIGHT_BEYOND_REASON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Might Beyond Reason: Put two +1/+1 counters on target creature.
// Delirium — Put three +1/+1 counters on that creature instead if there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIGHT_BEYOND_REASON, "Might Beyond Reason", "{3}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::If {
            condition: delirium(),
            then: Box::new(plus_one(Objects::Target(0), 3)),
            otherwise: Some(Box::new(plus_one(Objects::Target(0), 2))),
        },
    )
}
