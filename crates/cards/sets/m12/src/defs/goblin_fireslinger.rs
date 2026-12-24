use crate::ids::GOBLIN_FIRESLINGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Goblin Fireslinger: {T}: This creature deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_FIRESLINGER,
        "Goblin Fireslinger",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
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
