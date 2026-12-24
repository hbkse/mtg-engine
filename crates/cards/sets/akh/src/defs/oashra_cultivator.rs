use crate::helpers::*;
use crate::ids::OASHRA_CULTIVATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Oashra Cultivator: {2}{G}, {T}, Sacrifice this creature: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OASHRA_CULTIVATOR, "Oashra Cultivator", "{G}", &["Human", "Druid"], 0, 3)
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_text("{2}{G}, {T}, Sacrifice this creature: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
