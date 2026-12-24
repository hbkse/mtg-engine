use crate::helpers::*;
use crate::ids::FLAMEWAVE_INVOKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flamewave Invoker: {7}{R}: This creature deals 5 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEWAVE_INVOKER,
        "Flamewave Invoker",
        "{2}{R}",
        &["Goblin", "Mutant"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{7}{R}")],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(5, 0),
        )
        .with_text("{7}{R}: This creature deals 5 damage to target player or planeswalker."),
    )
}
