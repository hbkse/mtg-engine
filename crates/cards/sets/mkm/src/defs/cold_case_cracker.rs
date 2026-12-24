use crate::ids::COLD_CASE_CRACKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cold Case Cracker: Flying
// When this creature dies, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COLD_CASE_CRACKER,
        "Cold Case Cracker",
        "{3}{U}",
        &["Spirit", "Detective"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_dies(Effect::investigate())
            .with_text("When this creature dies, investigate."),
    )
}
