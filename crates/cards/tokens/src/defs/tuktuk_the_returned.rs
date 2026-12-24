use crate::tokens::creature;
use mtg_engine_core::card::{CardDefinition, CardType};

/// Tuktuk the Returned, a legendary 5/5 colorless Goblin Golem artifact
/// creature token. Tuktuk the Explorer's effect defines the token as
/// legendary (rule 111.4: a copiable characteristic, not an ability), so the
/// supertype is part of the definition; Scryfall's token data says it in
/// rules text instead ("Tuktuk the Returned is legendary."), which the token
/// data check reads as the supertype.
pub fn token() -> CardDefinition {
    creature("Tuktuk the Returned", &[], &["Goblin", "Golem"], 5, 5)
        .also_type(CardType::Artifact)
        .legendary()
}
