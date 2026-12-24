use crate::helpers::*;
use crate::ids::RESTLESS_BLOODSEEKER_BLOODSOAKED_REVELER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;

// Restless Bloodseeker: At the beginning of your end step, if you gained life this turn, create a Blood token.
// Sacrifice two Blood tokens: Transform this creature. Activate only as a sorcery.
// // Bloodsoaked Reveler: At the beginning of your end step, if you gained life this turn, create a Blood token.
// {4}{B}: Each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    let blood_at_end = || {
        Ability::triggered_if(
            Trigger::your_end_step(),
            gained_life_this_turn(),
            vec![],
            create_blood(Amount::Fixed(1)),
        )
        .with_text("At the beginning of your end step, if you gained life this turn, create a Blood token.")
    };
    CardDefinition::creature(
        RESTLESS_BLOODSEEKER_BLOODSOAKED_REVELER,
        "Restless Bloodseeker",
        "{1}{B}",
        &["Vampire"],
        1,
        3,
    )
    .with_ability(blood_at_end())
    .with_ability(
        Ability::activated_sorcery(
            vec![
                Cost::SacrificeMatching(blood_tokens_you_control()),
                Cost::SacrificeMatching(blood_tokens_you_control()),
            ],
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text(
            "Sacrifice two Blood tokens: Transform this creature. Activate only as a sorcery.",
        ),
    )
    .with_back_face(
        CardDefinition::creature(
            RESTLESS_BLOODSEEKER_BLOODSOAKED_REVELER,
            "Bloodsoaked Reveler",
            "",
            &["Vampire"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Black])
        .with_ability(blood_at_end())
        .with_ability(
            Ability::activated(vec![mana("{4}{B}")], vec![], drain(2))
                .with_text("{4}{B}: Each opponent loses 2 life and you gain 2 life."),
        ),
    )
}
