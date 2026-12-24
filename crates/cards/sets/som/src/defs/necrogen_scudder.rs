use crate::helpers::*;
use crate::ids::NECROGEN_SCUDDER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Necrogen Scudder: Flying
// When this creature enters, you lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROGEN_SCUDDER,
        "Necrogen Scudder",
        "{2}{B}",
        &["Phyrexian", "Horror"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(lose(3, PlayerRef::Controller))
            .with_text("When this creature enters, you lose 3 life."),
    )
}
