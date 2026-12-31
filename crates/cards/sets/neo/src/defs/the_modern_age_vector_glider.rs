use crate::helpers::*;
use crate::ids::THE_MODERN_AGE_VECTOR_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// The Modern Age: (As this Saga enters and after your draw step, add a lore counter.)
// I, II — Draw a card, then discard a card.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // Vector Glider: Flying
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_MODERN_AGE_VECTOR_GLIDER,
        "The Modern Age",
        "{1}{U}",
    )
    .with_ability(
        Ability::chapter(&[1, 2], vec![], draw_then_discard(1, 1))
            .with_text("I, II — Draw a card, then discard a card."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            THE_MODERN_AGE_VECTOR_GLIDER,
            "Vector Glider",
            "",
            &["Spirit"],
            2,
            3,
        )
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Flying]),
    )
}
