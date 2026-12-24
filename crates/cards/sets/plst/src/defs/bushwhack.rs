use crate::helpers::*;
use crate::ids::BUSHWHACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bushwhack: Choose one — Search your library for a basic land card, reveal it, put it into your hand, then shuffle; or target creature you control fights target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BUSHWHACK, "Bushwhack", "{G}").modal(vec![
        (
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                1,
                CardDestination::Hand,
            ),
        ),
        (
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creatures()),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ),
    ])
}
