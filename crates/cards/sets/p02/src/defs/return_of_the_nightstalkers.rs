use crate::helpers::*;
use crate::ids::RETURN_OF_THE_NIGHTSTALKERS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Return of the Nightstalkers: Return all Nightstalker permanent cards from your graveyard to the battlefield. Then destroy all Swamps you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        RETURN_OF_THE_NIGHTSTALKERS,
        "Return of the Nightstalkers",
        "{5}{B}{B}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    permanent_card(FilterZone::Graveyard)
                        .subtype("Nightstalker")
                        .you_control(),
                ),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().subtype("Swamp").you_control(),
            )),
        ]),
    )
}
