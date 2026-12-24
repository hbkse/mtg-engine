use crate::helpers::*;
use crate::ids::NEVERWINTER_DRYAD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Neverwinter Dryad: {2}, Sacrifice this creature: Search your library for a basic Forest card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEVERWINTER_DRYAD, "Neverwinter Dryad", "{G}", &["Dryad"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::search_library(
                    ObjectFilter::basic_land_card_in_library().subtype("Forest"),
                    1,
                    CardDestination::BattlefieldTapped,
                ),
            )
            .with_text("{2}, Sacrifice this creature: Search your library for a basic Forest card, put it onto the battlefield tapped, then shuffle."),
        )
}
