use crate::ids::VELVETWING_BUTTERFLIES_GAZE_IN_WONDER;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Velvetwing Butterflies: Flying
// // Gaze in Wonder: Tap one or two target creatures. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VELVETWING_BUTTERFLIES_GAZE_IN_WONDER,
        "Velvetwing Butterflies",
        "{2}{W}",
        &["Insect"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_adventure(
        CardDefinition::instant(
            VELVETWING_BUTTERFLIES_GAZE_IN_WONDER,
            "Gaze in Wonder",
            "{1}{W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            Effect::Tap(Objects::EachTarget),
        ),
    )
}
