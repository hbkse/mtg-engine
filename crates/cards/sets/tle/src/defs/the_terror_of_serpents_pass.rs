use crate::ids::THE_TERROR_OF_SERPENTS_PASS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// The Terror of Serpent's Pass: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_TERROR_OF_SERPENTS_PASS,
        "The Terror of Serpent's Pass",
        "{5}{U}{U}",
        &["Serpent"],
        8,
        8,
    )
    .legendary()
    .with_keywords(&[Keyword::Hexproof])
}
