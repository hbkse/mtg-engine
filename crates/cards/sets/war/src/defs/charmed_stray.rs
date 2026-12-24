use crate::helpers::*;
use crate::ids::CHARMED_STRAY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Charmed Stray: Lifelink
// When this creature enters, put a +1/+1 counter on each other creature you control named Charmed Stray.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHARMED_STRAY, "Charmed Stray", "{W}", &["Cat"], 1, 1)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::when_enters(plus_one_counter(Objects::Matching(
                creatures_you_control().named("Charmed Stray").other(),
            )))
            .with_text("When this creature enters, put a +1/+1 counter on each other creature you control named Charmed Stray."),
        )
}
