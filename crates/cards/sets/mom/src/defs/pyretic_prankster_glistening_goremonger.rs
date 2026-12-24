use crate::helpers::*;
use crate::ids::PYRETIC_PRANKSTER_GLISTENING_GOREMONGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Pyretic Prankster: {3}{B/P}: Transform this creature. Activate only as a sorcery. ({B/P} can be paid with either {B} or 2 life.)
// // Glistening Goremonger: When this creature dies, each opponent sacrifices an artifact or creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYRETIC_PRANKSTER_GLISTENING_GOREMONGER,
        "Pyretic Prankster",
        "{1}{R}",
        &["Devil"],
        2,
        1,
    )
    .with_ability(transform_ability(
        "{3}{B/P}",
        "{3}{B/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            PYRETIC_PRANKSTER_GLISTENING_GOREMONGER,
            "Glistening Goremonger",
            "",
            &["Phyrexian", "Devil"],
            3,
            2,
        )
        .with_color_indicator(&[Color::Red, Color::Black])
        .with_ability(
            Ability::when_dies(Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: artifact_or_creature(),
                count: Amount::Fixed(1),
            })
            .with_text("When this creature dies, each opponent sacrifices an artifact or creature of their choice."),
        ),
    )
}
