use crate::helpers::*;
use crate::ids::CHILD_OF_ALARA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Child of Alara: Trample
// When Child of Alara dies, destroy all nonland permanents. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHILD_OF_ALARA,
        "Child of Alara",
        "{W}{U}{B}{R}{G}",
        &["Avatar"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_dies(Effect::destroy_no_regeneration(Objects::Matching(
            nonland_permanent(),
        )))
        .with_text(
            "When Child of Alara dies, destroy all nonland permanents. They can't be regenerated.",
        ),
    )
}
