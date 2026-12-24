use crate::helpers::*;
use crate::ids::PARAPET_WATCHERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Parapet Watchers: {W/U}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARAPET_WATCHERS,
        "Parapet Watchers",
        "{2}{U}",
        &["Kithkin", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{W/U}")], vec![], Effect::pump_self(0, 1))
            .with_text("{W/U}: This creature gets +0/+1 until end of turn."),
    )
}
