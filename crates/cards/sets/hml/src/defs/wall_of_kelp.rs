use crate::helpers::*;
use crate::ids::WALL_OF_KELP;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Wall of Kelp: Defender (This creature can't attack.)
// {U}{U}, {T}: Create a 0/1 blue Plant Wall creature token with defender named Kelp.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_KELP,
        "Wall of Kelp",
        "{U}{U}",
        &["Plant", "Wall"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        // No Scryfall token set prints this Plant Wall.
        Ability::activated(
            vec![mana("{U}{U}"), Cost::Tap],
            vec![],
            Effect::create_tokens(
                CardDefinition::creature_token("Kelp", &[Color::Blue], &["Plant", "Wall"], 0, 1)
                    .with_keywords(&[Keyword::Defender]),
                1,
            ),
        )
        .with_text(
            "{U}{U}, {T}: Create a 0/1 blue Plant Wall creature token with defender named Kelp.",
        ),
    )
}
