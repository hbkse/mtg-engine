use crate::ids::DARKSTEEL_MYR;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Darksteel Myr: Indestructible (Damage and effects that say "destroy" don't destroy this creature. If its toughness is 0 or less, it still dies.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DARKSTEEL_MYR, "Darksteel Myr", "{3}", &["Myr"], 0, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Indestructible])
}
