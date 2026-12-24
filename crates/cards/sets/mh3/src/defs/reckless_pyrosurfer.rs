use crate::helpers::*;
use crate::ids::RECKLESS_PYROSURFER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Reckless Pyrosurfer: Haste
// Landfall — Whenever a land you control enters, this creature gains battle cry until end of turn. (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn. Each instance of battle cry triggers separately.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_PYROSURFER,
        "Reckless Pyrosurfer",
        "{1}{R}",
        &["Human", "Scout"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::gain_ability(Objects::This, Ability::battle_cry()),
        )
        .with_text("Landfall — Whenever a land you control enters, this creature gains battle cry until end of turn."),
    )
}
