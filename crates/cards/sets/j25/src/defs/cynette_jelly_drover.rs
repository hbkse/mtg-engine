use crate::helpers::*;
use crate::ids::CYNETTE_JELLY_DROVER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Cynette, Jelly Drover: When Cynette enters or dies, create a 1/1 blue Jellyfish creature token with flying.
// Creatures you control with flying get +1/+1.
pub fn card() -> CardDefinition {
    // Scryfall has no such token, so it's defined here (111.4).
    let jellyfish =
        CardDefinition::creature_token("Jellyfish", &[Color::Blue], &["Jellyfish"], 1, 1)
            .with_keywords(&[Keyword::Flying]);
    CardDefinition::creature(
        CYNETTE_JELLY_DROVER,
        "Cynette, Jelly Drover",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::create_tokens(jellyfish, 1),
        )
        .with_text(
            "When Cynette enters or dies, create a 1/1 blue Jellyfish creature token with flying.",
        ),
    )
    .with_ability(Ability::anthem(
        creatures_you_control().with_keyword(Keyword::Flying),
        1,
        1,
    ))
}
