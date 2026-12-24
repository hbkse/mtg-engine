use crate::helpers::*;
use crate::ids::ARMED_AND_ARMORED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Armed and Armored: Vehicles you control become artifact creatures until end of turn. Choose a Dwarf you control. Attach any number of Equipment you control to it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARMED_AND_ARMORED, "Armed and Armored", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2c: the Vehicles as the spell resolves.
            becomes_artifact_creature_all(),
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::permanent().subtype("Dwarf").you_control(),
                1,
            )
            .named("chosen"),
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::permanent().subtype("Equipment").you_control(),
            )
            .named("picked"),
            Effect::Attach {
                what: Objects::named("picked"),
                to: Objects::named("chosen"),
            },
        ]),
    )
}

fn becomes_artifact_creature_all() -> Effect {
    becomes_artifact_creature(
        Objects::Matching(ObjectFilter::permanent().subtype("Vehicle").you_control()),
        true,
    )
}
