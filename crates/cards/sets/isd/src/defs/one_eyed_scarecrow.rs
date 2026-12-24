use crate::ids::ONE_EYED_SCARECROW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// One-Eyed Scarecrow: Defender
// Creatures with flying your opponents control get -1/-0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ONE_EYED_SCARECROW,
        "One-Eyed Scarecrow",
        "{3}",
        &["Scarecrow"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .opponent_controls()
            .with_keyword(Keyword::Flying),
        -1,
        0,
    ))
}
