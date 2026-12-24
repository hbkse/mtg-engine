use crate::helpers::*;
use crate::ids::WEASELBACK_REDCAP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Weaselback Redcap: {1}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEASELBACK_REDCAP,
        "Weaselback Redcap",
        "{R}",
        &["Goblin", "Knight"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(2, 0))
            .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
    )
}
