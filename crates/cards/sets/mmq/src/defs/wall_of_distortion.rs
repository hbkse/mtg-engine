use crate::helpers::*;
use crate::ids::WALL_OF_DISTORTION;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Wall of Distortion: Defender (This creature can't attack.)
// {2}{B}, {T}: Target player discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_DISTORTION,
        "Wall of Distortion",
        "{2}{B}{B}",
        &["Wall"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("{2}{B}, {T}: Target player discards a card. Activate only as a sorcery."),
    )
}
