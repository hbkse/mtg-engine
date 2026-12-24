use crate::helpers::*;
use crate::ids::GRACEFUL_TAKEDOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Graceful Takedown: Any number of target enchanted creatures you control and up to one other target creature you control each deal damage equal to their power to target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRACEFUL_TAKEDOWN, "Graceful Takedown", "{1}{G}").spell(
        vec![
            // Rule 115.1: the opponent's creature first; the any-number
            // spec must be last.
            TargetSpec::object(opponents_creature()),
            TargetSpec::object(creatures_you_control()).optional(),
            TargetSpec::object(creatures_you_control().enchanted(true).other_than_target(1))
                .any_number(),
        ],
        // Rule 120.3: each source deals damage equal to its own power, all at
        // once.
        Effect::DealDamage {
            from: Objects::Matching(creatures_you_control().among_targets()),
            to: DamageTo::Target(0),
            amount: Amount::Quantity {
                of: Objects::DamageSource,
                what: Quantity::Power,
            },
        },
    )
}
