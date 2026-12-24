use crate::helpers::*;
use crate::ids::FAERIE_FORMATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Faerie Formation: Flying
// {3}{U}: Create a 1/1 blue Faerie creature token with flying. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_FORMATION,
        "Faerie Formation",
        "{4}{U}",
        &["Faerie"],
        5,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("eld", token_ids::FAERIE_1_1_BLUE_FLYING), 1),
                Effect::draw(1),
            ]),
        )
        .with_text("{3}{U}: Create a 1/1 blue Faerie creature token with flying. Draw a card."),
    )
}
