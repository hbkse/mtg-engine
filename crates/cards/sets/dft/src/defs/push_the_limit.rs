use crate::helpers::*;
use crate::ids::PUSH_THE_LIMIT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Push the Limit: Return all Mount and Vehicle cards from your graveyard to the battlefield. Sacrifice them at the beginning of the next end step.
// Vehicles you control become artifact creatures until end of turn. Creatures you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PUSH_THE_LIMIT, "Push the Limit", "{5}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Graveyard)
                        .you_own()
                        .subtype("Mount")
                        .subtype("Vehicle"),
                ),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("entered"),
            // Rule 603.7c: "them" are the permanents just returned; the
            // delayed trigger carries them as its objects.
            at_next_end_step(Effect::sacrifice(Objects::named("entered"))),
            // Rule 611.2c: the Vehicles and creatures you control as this
            // resolves (including those just returned).
            becomes_artifact_creature_all(),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
        ]),
    )
}

/// "Vehicles you control become artifact creatures until end of turn."
fn becomes_artifact_creature_all() -> Effect {
    becomes_artifact_creature(
        Objects::Matching(ObjectFilter::permanent().subtype("Vehicle").you_control()),
        true,
    )
}
