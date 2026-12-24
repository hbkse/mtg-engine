use crate::ids::CHANDRAS_MAGMUTT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Chandra's Magmutt: {T}: This creature deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANDRAS_MAGMUTT,
        "Chandra's Magmutt",
        "{1}{R}",
        &["Elemental", "Dog"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to target player or planeswalker."),
    )
}
