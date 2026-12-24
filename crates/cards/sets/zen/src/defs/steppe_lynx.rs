use crate::helpers::*;
use crate::ids::STEPPE_LYNX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Steppe Lynx: Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEPPE_LYNX, "Steppe Lynx", "{W}", &["Cat"], 0, 1).with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2))
            .with_text("Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn."),
    )
}
