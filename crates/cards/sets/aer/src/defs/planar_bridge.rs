use crate::helpers::*;
use crate::ids::PLANAR_BRIDGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Planar Bridge: {8}, {T}: Search your library for a permanent card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PLANAR_BRIDGE, "Planar Bridge", "{6}")
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{8}"), Cost::Tap],
                vec![],
                Effect::search_library(
                    permanent_card(FilterZone::Library),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("{8}, {T}: Search your library for a permanent card, put it onto the battlefield, then shuffle."),
        )
}
