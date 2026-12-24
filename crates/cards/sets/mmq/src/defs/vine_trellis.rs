use crate::ids::VINE_TRELLIS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Vine Trellis: Defender (This creature can't attack.)
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINE_TRELLIS,
        "Vine Trellis",
        "{1}{G}",
        &["Plant", "Wall"],
        0,
        4,
    )
    .with_keywords(&[Defender])
    .with_ability(Ability::tap_for_mana(ManaType::Green))
}
