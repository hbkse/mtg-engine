use crate::helpers::*;
use crate::ids::VAMPIRIC_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Vampiric Spirit: Flying
// When this creature enters, you lose 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRIC_SPIRIT,
        "Vampiric Spirit",
        "{2}{B}{B}",
        &["Spirit"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(lose(4, PlayerRef::Controller))
            .with_text("When this creature enters, you lose 4 life."),
    )
}
