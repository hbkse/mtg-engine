use crate::helpers::*;
use crate::ids::SPYGLASS_SIREN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Spyglass Siren: Flying
// When this creature enters, create a Map token. (It's an artifact with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPYGLASS_SIREN,
        "Spyglass Siren",
        "{U}",
        &["Siren", "Pirate"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(create_maps(Amount::Fixed(1)))
            .with_text("When this creature enters, create a Map token."),
    )
}
