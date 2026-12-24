use crate::helpers::*;
use crate::ids::FROZEN_SHADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Frozen Shade: {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FROZEN_SHADE, "Frozen Shade", "{2}{B}", &["Shade"], 0, 1).with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
