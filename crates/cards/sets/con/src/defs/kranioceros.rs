use crate::helpers::*;
use crate::ids::KRANIOCEROS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kranioceros: {1}{W}: This creature gets +0/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KRANIOCEROS, "Kranioceros", "{4}{R}", &["Beast"], 5, 2).with_ability(
        Ability::activated(vec![mana("{1}{W}")], vec![], Effect::pump_self(0, 3))
            .with_text("{1}{W}: This creature gets +0/+3 until end of turn."),
    )
}
