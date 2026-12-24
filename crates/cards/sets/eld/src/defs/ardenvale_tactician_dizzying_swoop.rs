use crate::ids::ARDENVALE_TACTICIAN_DIZZYING_SWOOP;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ardenvale Tactician: Flying
// // Dizzying Swoop: Tap up to two target creatures. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARDENVALE_TACTICIAN_DIZZYING_SWOOP,
        "Ardenvale Tactician",
        "{1}{W}{W}",
        &["Human", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_adventure(
        CardDefinition::instant(
            ARDENVALE_TACTICIAN_DIZZYING_SWOOP,
            "Dizzying Swoop",
            "{1}{W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::Tap(Objects::EachTarget),
        ),
    )
}
