use crate::helpers::*;
use crate::ids::VILLAGE_BELL_RINGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Village Bell-Ringer: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, untap all creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILLAGE_BELL_RINGER,
        "Village Bell-Ringer",
        "{2}{W}",
        &["Human", "Scout"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::when_enters(Effect::Untap(Objects::Matching(creatures_you_control())))
            .with_text("When this creature enters, untap all creatures you control."),
    )
}
