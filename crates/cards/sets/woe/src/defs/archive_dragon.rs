use crate::ids::ARCHIVE_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Archive Dragon: Flying
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// When this creature enters, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHIVE_DRAGON,
        "Archive Dragon",
        "{4}{U}{U}",
        &["Dragon", "Wizard"],
        4,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
    )
}
