use crate::helpers::*;
use crate::ids::GRAVEL_HIDE_GOBLIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Gravel-Hide Goblin: {3}{G}: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVEL_HIDE_GOBLIN,
        "Gravel-Hide Goblin",
        "{1}{R}",
        &["Goblin", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{G}")], vec![], Effect::pump_self(2, 2))
            .with_text("{3}{G}: This creature gets +2/+2 until end of turn."),
    )
}
