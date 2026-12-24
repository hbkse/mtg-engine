use crate::helpers::*;
use crate::ids::DAI_LI_CENSOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dai Li Censor: {1}, Sacrifice another creature: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAI_LI_CENSOR,
        "Dai Li Censor",
        "{1}{B}",
        &["Human", "Soldier", "Advisor"],
        2,
        1,
    )
    .with_ability(
        Ability::activated_once_per_turn(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("{1}, Sacrifice another creature: This creature gets +2/+2 until end of turn. Activate only once each turn."),
    )
}
