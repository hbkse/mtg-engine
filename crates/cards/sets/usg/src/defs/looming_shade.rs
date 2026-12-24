use crate::helpers::*;
use crate::ids::LOOMING_SHADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Looming Shade: {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOOMING_SHADE, "Looming Shade", "{2}{B}", &["Shade"], 1, 1)
        .with_ability(
            Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
                .with_text("{B}: This creature gets +1/+1 until end of turn."),
        )
}
