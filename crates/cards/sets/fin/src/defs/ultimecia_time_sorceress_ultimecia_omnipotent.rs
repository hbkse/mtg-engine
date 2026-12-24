use crate::helpers::*;
use crate::ids::ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;

// Ultimecia, Time Sorceress: Whenever Ultimecia enters or attacks, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// At the beginning of your end step, you may pay {4}{U}{U}{B}{B} and exile eight cards from your graveyard. If you do, transform Ultimecia.
// // Ultimecia, Omnipotent: Menace (This creature can't be blocked except by two or more creatures.)
// Time Compression — When this creature transforms into Ultimecia, Omnipotent, take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT,
        "Ultimecia, Time Sorceress",
        "{3}{U}{B}",
        &["Human", "Warlock"],
        4,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::surveil(2),
        )
        .with_text("Whenever Ultimecia enters or attacks, surveil 2."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            // Rule 118.12: both are paid, or neither.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAndExileFromGraveyard {
                    mana: cost("{4}{U}{U}{B}{B}"),
                    count: 8,
                },
                then: Some(Box::new(Effect::Transform(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may pay {4}{U}{U}{B}{B} and exile eight cards from your graveyard. If you do, transform Ultimecia."),
    )
    .with_back_face(
        CardDefinition::creature(
            ULTIMECIA_TIME_SORCERESS_ULTIMECIA_OMNIPOTENT,
            "Ultimecia, Omnipotent",
            "",
            &["Nightmare", "Warlock"],
            7,
            7,
        )
        .legendary()
        .with_color_indicator(&[Color::Blue, Color::Black])
        .with_keywords(&[Menace])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![],
                // Rule 500.7.
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
            )
            .with_text("Time Compression — When this creature transforms into Ultimecia, Omnipotent, take an extra turn after this one."),
        ),
    )
}
