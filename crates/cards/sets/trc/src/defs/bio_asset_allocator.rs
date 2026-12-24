use crate::helpers::*;
use crate::ids::BIO_ASSET_ALLOCATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::Predicate;

// Bio-Asset Allocator: Artifact creatures you control have "Whenever this creature attacks, each opponent loses 1 life and you gain 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIO_ASSET_ALLOCATOR,
        "Bio-Asset Allocator",
        "{3}{B}{B}",
        &["Borg"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    // Itself too: it's an artifact creature.
    .with_ability(have(
        creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
        Ability::when_attacks(drain(1)).with_text(
            "Whenever this creature attacks, each opponent loses 1 life and you gain 1 life.",
        ),
    ))
}
