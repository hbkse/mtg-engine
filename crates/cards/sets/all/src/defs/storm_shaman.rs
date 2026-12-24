use crate::helpers::*;
use crate::ids::STORM_SHAMAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Storm Shaman: {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORM_SHAMAN,
        "Storm Shaman",
        "{2}{R}",
        &["Human", "Cleric", "Shaman"],
        0,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
