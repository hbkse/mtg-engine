use crate::ids::SANCTUM_PLOWBEAST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Sanctum Plowbeast: Defender (This creature can't attack.)
// Plainscycling {2}, islandcycling {2} ({2}, Discard this card: Search your library for a Plains or Island card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTUM_PLOWBEAST,
        "Sanctum Plowbeast",
        "{4}{W}{U}",
        &["Beast"],
        3,
        6,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::typecycling("Plains", "{2}"))
    .with_ability(Ability::typecycling("Island", "{2}"))
}
