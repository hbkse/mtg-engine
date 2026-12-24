use crate::helpers::*;
use crate::ids::BLIGHTREAPER_THALLID_BLIGHTSOWER_THALLID;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Blightreaper Thallid: {3}{G/P}: Transform this creature. Activate only as a sorcery. ({G/P} can be paid with either {G} or 2 life.)
// // Blightsower Thallid: When this creature transforms into Blightsower Thallid or dies, create a 1/1 green Phyrexian Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTREAPER_THALLID_BLIGHTSOWER_THALLID,
        "Blightreaper Thallid",
        "{1}{B}",
        &["Fungus"],
        2,
        2,
    )
    .with_ability(transform_ability(
        "{3}{G/P}",
        "{3}{G/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            BLIGHTREAPER_THALLID_BLIGHTSOWER_THALLID,
            "Blightsower Thallid",
            "",
            &["Phyrexian", "Fungus"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Black, Color::Green])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::transforms_into_this(), Trigger::this_dies()]),
                vec![],
                Effect::create_tokens(token("mom", token_ids::PHYREXIAN_SAPROLING), 1),
            )
            .with_text("When this creature transforms into Blightsower Thallid or dies, create a 1/1 green Phyrexian Saproling creature token."),
        ),
    )
}
