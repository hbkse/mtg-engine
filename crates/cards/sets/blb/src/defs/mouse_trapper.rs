use crate::helpers::*;
use crate::ids::MOUSE_TRAPPER;
use mtg_engine_core::ability::Keyword::Flash;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mouse Trapper: Flash
// Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOUSE_TRAPPER,
        "Mouse Trapper",
        "{2}{W}",
        &["Mouse", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(valiant(
        vec![TargetSpec::object(opponents_creature())],
        Effect::Tap(Objects::Target(0)),
        "Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, tap target creature an opponent controls.",
    ))
}
