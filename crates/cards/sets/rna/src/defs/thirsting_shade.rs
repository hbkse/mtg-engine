use crate::helpers::*;
use crate::ids::THIRSTING_SHADE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thirsting Shade: Lifelink
// {2}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THIRSTING_SHADE, "Thirsting Shade", "{B}", &["Shade"], 1, 1)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::activated(vec![mana("{2}{B}")], vec![], Effect::pump_self(1, 1))
                .with_text("{2}{B}: This creature gets +1/+1 until end of turn."),
        )
}
