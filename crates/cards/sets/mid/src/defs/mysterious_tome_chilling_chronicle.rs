use crate::helpers::*;
use crate::ids::MYSTERIOUS_TOME_CHILLING_CHRONICLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Mysterious Tome: {2}, {T}: Draw a card. Transform this artifact.
// // Chilling Chronicle: {1}, {T}: Tap target nonland permanent. Transform this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        MYSTERIOUS_TOME_CHILLING_CHRONICLE,
        "Mysterious Tome",
        "{2}{U}",
    )
    .with_subtypes(&["Book"])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::Transform(Objects::This)]),
        )
        .with_text("{2}, {T}: Draw a card. Transform this artifact."),
    )
    .with_back_face(
        CardDefinition::artifact(MYSTERIOUS_TOME_CHILLING_CHRONICLE, "Chilling Chronicle", "")
            .with_subtypes(&["Book"])
            .with_color_indicator(&[Color::Blue])
            .with_ability(
                Ability::activated(
                    vec![mana("{1}"), Cost::Tap],
                    vec![TargetSpec::object(nonland_permanent())],
                    Effect::seq(vec![
                        Effect::Tap(Objects::Target(0)),
                        Effect::Transform(Objects::This),
                    ]),
                )
                .with_text("{1}, {T}: Tap target nonland permanent. Transform this artifact."),
            ),
    )
}
