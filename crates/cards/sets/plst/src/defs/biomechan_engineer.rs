use crate::helpers::*;
use crate::ids::BIOMECHAN_ENGINEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Biomechan Engineer: When this creature enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// {8}: Draw two cards and create a 2/2 colorless Robot artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIOMECHAN_ENGINEER,
        "Biomechan Engineer",
        "{G}{U}",
        &["Insect", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
        )
        .with_text("When this creature enters, create a Lander token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{8}")],
            vec![],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::create_tokens(token("eoe", token_ids::ROBOT_2_2_COLORLESS), 1),
            ]),
        )
        .with_text("{8}: Draw two cards and create a 2/2 colorless Robot artifact creature token."),
    )
}
