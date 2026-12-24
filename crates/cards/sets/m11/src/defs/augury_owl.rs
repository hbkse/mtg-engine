use crate::ids::AUGURY_OWL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Augury Owl: Flying
// When this creature enters, scry 3. (Look at the top three cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AUGURY_OWL, "Augury Owl", "{1}{U}", &["Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::scry(3)).with_text("When this creature enters, scry 3."),
        )
}
