use crate::helpers::*;
use crate::ids::VEILED_SHADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Veiled Shade: {1}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEILED_SHADE, "Veiled Shade", "{2}{B}", &["Shade"], 2, 2).with_ability(
        Ability::activated(vec![mana("{1}{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{1}{B}: This creature gets +1/+1 until end of turn."),
    )
}
