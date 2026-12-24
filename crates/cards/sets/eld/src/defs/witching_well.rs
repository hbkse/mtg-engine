use crate::helpers::*;
use crate::ids::WITCHING_WELL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Witching Well: When this artifact enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// {3}{U}, Sacrifice this artifact: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WITCHING_WELL, "Witching Well", "{U}")
        .with_ability(
            Ability::when_enters(Effect::scry(2)).with_text("When this artifact enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{U}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(2),
            )
            .with_text("{3}{U}, Sacrifice this artifact: Draw two cards."),
        )
}
