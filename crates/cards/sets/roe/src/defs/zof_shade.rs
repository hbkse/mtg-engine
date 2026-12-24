use crate::helpers::*;
use crate::ids::ZOF_SHADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Zof Shade: {2}{B}: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZOF_SHADE, "Zof Shade", "{3}{B}", &["Shade"], 2, 2).with_ability(
        Ability::activated(vec![mana("{2}{B}")], vec![], Effect::pump_self(2, 2))
            .with_text("{2}{B}: This creature gets +2/+2 until end of turn."),
    )
}
