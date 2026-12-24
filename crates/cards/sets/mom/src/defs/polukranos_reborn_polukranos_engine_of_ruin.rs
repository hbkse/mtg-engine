use crate::helpers::*;
use crate::ids::POLUKRANOS_REBORN_POLUKRANOS_ENGINE_OF_RUIN;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Lifelink, Reach},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Polukranos Reborn: Reach
// {6}{W/P}: Transform Polukranos Reborn. Activate only as a sorcery. ({W/P} can be paid with either {W} or 2 life.)
// // Polukranos, Engine of Ruin: Reach, lifelink
// Whenever Polukranos or another nontoken Hydra you control dies, create a 3/3 green and white Phyrexian Hydra creature token with reach and a 3/3 green and white Phyrexian Hydra creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POLUKRANOS_REBORN_POLUKRANOS_ENGINE_OF_RUIN,
        "Polukranos Reborn",
        "{G}{G}{G}",
        &["Hydra"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(transform_ability(
        "{6}{W/P}",
        "{6}{W/P}: Transform Polukranos Reborn. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            POLUKRANOS_REBORN_POLUKRANOS_ENGINE_OF_RUIN,
            "Polukranos, Engine of Ruin",
            "",
            &["Phyrexian", "Hydra"],
            6,
            6,
        )
        .legendary()
        .with_color_indicator(&[Color::Green, Color::White])
        .with_keywords(&[Reach, Lifelink])
        .with_ability(
            // "Another" qualifies only the Hydras: this creature itself
            // counts whatever it is.
            Ability::triggered(
                Trigger::dies(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent()
                        .subtype("Hydra")
                        .you_control()
                        .token(false)
                        .other(),
                ])),
                vec![],
                Effect::create_together(vec![
                    Effect::create_tokens(
                        token("mom", token_ids::PHYREXIAN_HYDRA_3_3_WHITE_GREEN_REACH),
                        1,
                    ),
                    Effect::create_tokens(
                        token("mom", token_ids::PHYREXIAN_HYDRA_3_3_WHITE_GREEN_LIFELINK),
                        1,
                    ),
                ]),
            )
            .with_text("Whenever Polukranos or another nontoken Hydra you control dies, create a 3/3 green and white Phyrexian Hydra creature token with reach and a 3/3 green and white Phyrexian Hydra creature token with lifelink."),
        ),
    )
}
