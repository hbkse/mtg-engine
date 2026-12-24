use crate::helpers::*;
use crate::ids::STONEWOOD_INVOKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Stonewood Invoker: {7}{G}: This creature gets +5/+5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEWOOD_INVOKER,
        "Stonewood Invoker",
        "{1}{G}",
        &["Elf", "Mutant"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{7}{G}")], vec![], Effect::pump_self(5, 5))
            .with_text("{7}{G}: This creature gets +5/+5 until end of turn."),
    )
}
