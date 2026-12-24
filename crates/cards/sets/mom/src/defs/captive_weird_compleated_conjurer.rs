use crate::helpers::*;
use crate::ids::CAPTIVE_WEIRD_COMPLEATED_CONJURER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::mana::Color;

// Captive Weird: Defender
// {3}{R/P}: Transform this creature. Activate only as a sorcery. ({R/P} can be paid with either {R} or 2 life.)
// // Compleated Conjurer: When this creature transforms into Compleated Conjurer, exile the top card of your library. Until the end of your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPTIVE_WEIRD_COMPLEATED_CONJURER,
        "Captive Weird",
        "{U}",
        &["Weird"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(transform_ability(
        "{3}{R/P}",
        "{3}{R/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            CAPTIVE_WEIRD_COMPLEATED_CONJURER,
            "Compleated Conjurer",
            "",
            &["Phyrexian", "Weird"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Red, Color::Blue])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![],
                may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
            )
            .with_text("When this creature transforms into Compleated Conjurer, exile the top card of your library. Until the end of your next turn, you may play that card."),
        ),
    )
}
