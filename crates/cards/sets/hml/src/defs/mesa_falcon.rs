use crate::helpers::*;
use crate::ids::MESA_FALCON;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mesa Falcon: Flying
// {1}{W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MESA_FALCON, "Mesa Falcon", "{1}{W}", &["Bird"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(vec![mana("{1}{W}")], vec![], Effect::pump_self(0, 1))
                .with_text("{1}{W}: This creature gets +0/+1 until end of turn."),
        )
}
