use crate::ids::ROLE_REVERSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, SharedQuality, TargetSpec, Together};

// Role Reversal: Exchange control of two target permanents that share a permanent type.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROLE_REVERSAL, "Role Reversal", "{U}{U}{R}").spell(
        vec![
            // Rule 110.4.
            TargetSpec::object(ObjectFilter::permanent())
                .together(Together::Share(SharedQuality::PermanentType)),
            TargetSpec::object(ObjectFilter::permanent()),
        ],
        Effect::ExchangeControl {
            a: Objects::Target(0),
            b: Objects::Target(1),
        },
    )
}
