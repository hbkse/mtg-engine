use crate::helpers::*;
use crate::ids::DAWNTREADER_ELK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Dawntreader Elk: {G}, Sacrifice this creature: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAWNTREADER_ELK, "Dawntreader Elk", "{1}{G}", &["Elk"], 2, 2).with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::SacrificeThis],
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_text("{G}, Sacrifice this creature: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
