use crate::ids::THE_WALLS_OF_BA_SING_SE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::target::ObjectFilter;

// The Walls of Ba Sing Se: Defender
// Other permanents you control have indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_WALLS_OF_BA_SING_SE,
        "The Walls of Ba Sing Se",
        "{8}",
        &["Wall"],
        0,
        30,
    )
    .also_type(Artifact)
    .legendary()
    .with_keywords(&[Defender])
    .with_ability(Ability::grant(
        ObjectFilter::permanent().you_control().other(),
        Indestructible,
    ))
}
