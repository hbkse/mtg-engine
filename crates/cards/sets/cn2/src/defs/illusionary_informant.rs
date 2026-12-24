use crate::helpers::*;
use crate::ids::ILLUSIONARY_INFORMANT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Illusionary Informant: Draft this card face up.
// During the draft, you may turn this card face down. If you do, look at the next card drafted by a player of your choice.
// Flying
pub fn card() -> CardDefinition {
    // Our games don't begin with a draft: "Draft this card face up. During the draft, you may turn this
    // card face down ..." never applied.
    CardDefinition::creature(
        ILLUSIONARY_INFORMANT,
        "Illusionary Informant",
        "{1}{U}",
        &["Bird", "Illusion"],
        1,
        3,
    )
    .with_ability(refers_to_the_draft())
    .with_keywords(&[Keyword::Flying])
}
