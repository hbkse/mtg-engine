use crate::helpers::*;
use crate::ids::PYROCLASTIC_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pyroclastic Elemental: {1}{R}{R}: This creature deals 1 damage to target player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYROCLASTIC_ELEMENTAL,
        "Pyroclastic Elemental",
        "{3}{R}{R}",
        &["Elemental"],
        5,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}{R}")],
            vec![TargetSpec::player()],
            Effect::damage(1, 0),
        )
        .with_text("{1}{R}{R}: This creature deals 1 damage to target player."),
    )
}
