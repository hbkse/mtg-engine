use crate::ids::HEIR_OF_FALKENRATH_HEIR_TO_THE_NIGHT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Heir of Falkenrath: Discard a card: Transform this creature. Activate only once each turn.
// // Heir to the Night: Flying
pub fn card() -> CardDefinition {
    let night = CardDefinition::creature(
        HEIR_OF_FALKENRATH_HEIR_TO_THE_NIGHT,
        "Heir to the Night",
        "",
        &["Vampire", "Berserker"],
        3,
        2,
    )
    .with_color_indicator(&[Color::Black])
    .with_keywords(&[Keyword::Flying]);
    CardDefinition::creature(
        HEIR_OF_FALKENRATH_HEIR_TO_THE_NIGHT,
        "Heir of Falkenrath",
        "{1}{B}",
        &["Vampire"],
        2,
        1,
    )
    .with_ability(
        Ability::activated_once_per_turn(
            vec![Cost::DiscardCard],
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("Discard a card: Transform this creature. Activate only once each turn."),
    )
    .with_back_face(night)
}
