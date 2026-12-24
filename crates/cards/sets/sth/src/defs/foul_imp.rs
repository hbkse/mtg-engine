use crate::helpers::*;
use crate::ids::FOUL_IMP;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Foul Imp: Flying
// When this creature enters, you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FOUL_IMP, "Foul Imp", "{B}{B}", &["Imp"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(lose(2, PlayerRef::Controller))
                .with_text("When this creature enters, you lose 2 life."),
        )
}
