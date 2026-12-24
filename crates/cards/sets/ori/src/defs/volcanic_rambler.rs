use crate::helpers::*;
use crate::ids::VOLCANIC_RAMBLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Volcanic Rambler: {2}{R}: This creature deals 1 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLCANIC_RAMBLER,
        "Volcanic Rambler",
        "{5}{R}",
        &["Elemental"],
        6,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(1, 0),
        )
        .with_text("{2}{R}: This creature deals 1 damage to target player or planeswalker."),
    )
}
