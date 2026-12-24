use crate::helpers::*;
use crate::ids::RECKLESS_LACKEY;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{FirstStrike, Haste},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Reckless Lackey: First strike, haste
// {2}{R}, Sacrifice this creature: Draw a card and create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_LACKEY,
        "Reckless Lackey",
        "{R}",
        &["Goblin", "Pirate"],
        1,
        2,
    )
    .with_keywords(&[FirstStrike, Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::create_tokens(token("otj", token_ids::TREASURE), 1),
            ]),
        )
        .with_text("{2}{R}, Sacrifice this creature: Draw a card and create a Treasure token."),
    )
}
