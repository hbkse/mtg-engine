use crate::ids::RUNE_SEALED_WALL;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;

// Rune-Sealed Wall: Defender. {T}: Surveil 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNE_SEALED_WALL,
        "Rune-Sealed Wall",
        "{2}{U}",
        &["Wall"],
        0,
        6,
    )
    .also_type(Artifact)
    .with_keywords(&[Defender])
    .with_ability(Ability::activated(
        vec![Cost::Tap],
        vec![],
        Effect::surveil(1),
    ).with_text("{T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)"))
}
