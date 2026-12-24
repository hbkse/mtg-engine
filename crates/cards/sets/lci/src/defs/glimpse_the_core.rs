use crate::ids::GLIMPSE_THE_CORE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glimpse the Core: Choose one —
// • Search your library for a basic Forest card, put that card onto the battlefield tapped, then shuffle.
// • Return target Cave card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLIMPSE_THE_CORE, "Glimpse the Core", "{1}{G}").modal(vec![
        (
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library().subtype("Forest"),
                1,
                CardDestination::BattlefieldTapped,
            ),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype("Cave"),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
        ),
    ])
}
