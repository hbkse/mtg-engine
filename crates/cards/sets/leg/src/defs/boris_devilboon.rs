use crate::helpers::*;
use crate::ids::BORIS_DEVILBOON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Boris Devilboon: {2}{B}{R}, {T}: Create a 1/1 black and red Demon creature token named Minor Demon.
pub fn card() -> CardDefinition {
    // Scryfall has no Minor Demon token card.
    let minor_demon = CardDefinition::creature_token(
        "Minor Demon",
        &[Color::Black, Color::Red],
        &["Demon"],
        1,
        1,
    );
    CardDefinition::creature(
        BORIS_DEVILBOON,
        "Boris Devilboon",
        "{3}{B}{R}",
        &["Zombie", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}{R}"), Cost::Tap],
            vec![],
            Effect::create_tokens(minor_demon, 1),
        )
        .with_text(
            "{2}{B}{R}, {T}: Create a 1/1 black and red Demon creature token named Minor Demon.",
        ),
    )
}
