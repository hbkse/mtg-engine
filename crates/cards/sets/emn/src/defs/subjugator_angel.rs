use crate::helpers::*;
use crate::ids::SUBJUGATOR_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Subjugator Angel: Flying
// When this creature enters, tap all creatures your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUBJUGATOR_ANGEL,
        "Subjugator Angel",
        "{4}{W}{W}",
        &["Angel"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::Tap(Objects::Matching(opponents_creatures())))
            .with_text("When this creature enters, tap all creatures your opponents control."),
    )
}
