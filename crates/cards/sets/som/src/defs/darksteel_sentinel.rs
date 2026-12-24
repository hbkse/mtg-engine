use crate::ids::DARKSTEEL_SENTINEL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Darksteel Sentinel: Flash (You may cast this spell any time you could cast an instant.)
// Vigilance
// Indestructible (Damage and effects that say "destroy" don't destroy this creature. If its toughness is 0 or less, it's still put into its owner's graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKSTEEL_SENTINEL,
        "Darksteel Sentinel",
        "{6}",
        &["Golem"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flash, Keyword::Vigilance, Keyword::Indestructible])
}
