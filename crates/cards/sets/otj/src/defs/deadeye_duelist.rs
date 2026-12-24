use crate::helpers::*;
use crate::ids::DEADEYE_DUELIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Deadeye Duelist: Reach
// {1}, {T}: This creature deals 1 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADEYE_DUELIST,
        "Deadeye Duelist",
        "{1}{R}",
        &["Human", "Assassin"],
        1,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::damage(1, 0),
        )
        .with_text("{1}, {T}: This creature deals 1 damage to target opponent."),
    )
}
