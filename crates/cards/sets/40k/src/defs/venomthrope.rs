use crate::ids::VENOMTHROPE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Venomthrope: Flying, deathtouch, hexproof
pub fn card() -> CardDefinition {
    CardDefinition::creature(VENOMTHROPE, "Venomthrope", "{1}{G}{U}", &["Tyranid"], 2, 2)
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch, Keyword::Hexproof])
}
