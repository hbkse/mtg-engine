use crate::helpers::*;
use crate::ids::SKYCOACH_CONDUCTOR_ALL_ABOARD;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Skycoach Conductor: Flash
// Flying, vigilance
// This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // All Aboard: Exile target non-Pilot creature you control, then return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYCOACH_CONDUCTOR_ALL_ABOARD,
        "Skycoach Conductor",
        "{2}{U}",
        &["Bird", "Pilot"],
        2,
        3,
    )
    .with_keywords(&[Flash, Flying, Vigilance])
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::instant(SKYCOACH_CONDUCTOR_ALL_ABOARD, "All Aboard", "{U}").spell(
            vec![TargetSpec::object(
                creatures_you_control().not_subtype("Pilot"),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        ),
    )
}
