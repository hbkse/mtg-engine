use crate::helpers::*;
use crate::ids::MIGHT_OF_THE_MASSES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Might of the Masses: Target creature gets +1/+1 until end of turn for each creature you control.
pub fn card() -> CardDefinition {
    // The count is taken once, as it resolves (rule 608.2h).
    CardDefinition::instant(MIGHT_OF_THE_MASSES, "Might of the Masses", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::Pump {
            what: Objects::Target(0),
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        },
    )
}
