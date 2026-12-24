use crate::helpers::*;
use crate::ids::FROSTBURN_WEIRD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Frostburn Weird: {U/R}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROSTBURN_WEIRD,
        "Frostburn Weird",
        "{U/R}{U/R}",
        &["Weird"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{U/R}")], vec![], Effect::pump_self(1, -1))
            .with_text("{U/R}: This creature gets +1/-1 until end of turn."),
    )
}
