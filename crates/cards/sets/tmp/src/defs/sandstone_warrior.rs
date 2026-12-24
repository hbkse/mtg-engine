use crate::helpers::*;
use crate::ids::SANDSTONE_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sandstone Warrior: First strike (This creature deals combat damage before creatures without first strike.)
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDSTONE_WARRIOR,
        "Sandstone Warrior",
        "{2}{R}{R}",
        &["Human", "Soldier", "Warrior"],
        1,
        3,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
