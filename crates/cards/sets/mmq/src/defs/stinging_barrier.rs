use crate::helpers::*;
use crate::ids::STINGING_BARRIER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Stinging Barrier: Defender (This creature can't attack.)
// {U}, {T}: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STINGING_BARRIER,
        "Stinging Barrier",
        "{2}{U}{U}",
        &["Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{U}, {T}: This creature deals 1 damage to any target."),
    )
}
