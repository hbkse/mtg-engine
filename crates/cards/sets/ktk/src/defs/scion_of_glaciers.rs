use crate::helpers::*;
use crate::ids::SCION_OF_GLACIERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Scion of Glaciers: {U}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCION_OF_GLACIERS,
        "Scion of Glaciers",
        "{2}{U}{U}",
        &["Elemental"],
        2,
        5,
    )
    .with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::pump_self(1, -1))
            .with_text("{U}: This creature gets +1/-1 until end of turn."),
    )
}
