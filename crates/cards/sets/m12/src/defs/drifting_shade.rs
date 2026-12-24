use crate::helpers::*;
use crate::ids::DRIFTING_SHADE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Drifting Shade: Flying
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRIFTING_SHADE, "Drifting Shade", "{3}{B}", &["Shade"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
                .with_text("{B}: This creature gets +1/+1 until end of turn."),
        )
}
