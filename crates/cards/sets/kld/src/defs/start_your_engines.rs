use crate::helpers::*;
use crate::ids::START_YOUR_ENGINES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Start Your Engines: Vehicles you control become artifact creatures until end of turn. Creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(START_YOUR_ENGINES, "Start Your Engines", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2c: the Vehicles as the spell resolves.
            becomes_artifact_creature(
                Objects::Matching(ObjectFilter::permanent().subtype("Vehicle").you_control()),
                true,
            ),
            // They are creatures by now, so they get the bonus too.
            pump_all(creatures_you_control(), 2.into()),
        ]),
    )
}
