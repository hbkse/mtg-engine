use crate::helpers::*;
use crate::ids::FONT_OF_FERTILITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Font of Fertility: {1}{G}, Sacrifice this enchantment: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FONT_OF_FERTILITY, "Font of Fertility", "{G}").with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::SacrificeThis],
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        )
        .with_text("{1}{G}, Sacrifice this enchantment: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
    )
}
