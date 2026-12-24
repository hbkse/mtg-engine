use crate::helpers::*;
use crate::ids::CARTOGRAPHERS_COMPANION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;

// Cartographer's Companion: When this creature enters, create a Map token. (It's an artifact with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARTOGRAPHERS_COMPANION,
        "Cartographer's Companion",
        "{3}",
        &["Gnome"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(create_maps(Amount::Fixed(1)))
            .with_text("When this creature enters, create a Map token."),
    )
}
