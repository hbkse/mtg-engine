use crate::helpers::*;
use crate::ids::FRONTIER_GUIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Frontier Guide: {3}{G}, {T}: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRONTIER_GUIDE, "Frontier Guide", "{1}{G}", &["Elf", "Scout"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{3}{G}"), Cost::Tap],
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_text("{3}{G}, {T}: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
