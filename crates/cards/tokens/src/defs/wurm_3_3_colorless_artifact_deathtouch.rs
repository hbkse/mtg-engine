use crate::tokens::creature;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;

/// A 3/3 colorless Phyrexian Wurm artifact creature token with deathtouch
/// (rule 111.4; only Wurmcoil Engine makes it, and its Oracle text says
/// Phyrexian).
pub fn token() -> CardDefinition {
    creature("Phyrexian Wurm", &[], &["Phyrexian", "Wurm"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Deathtouch])
}
