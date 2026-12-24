use crate::helpers::*;
use crate::ids::PEARL_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pearl Dragon: Flying
// {1}{W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PEARL_DRAGON, "Pearl Dragon", "{4}{W}{W}", &["Dragon"], 4, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(vec![mana("{1}{W}")], vec![], Effect::pump_self(0, 1))
                .with_text("{1}{W}: This creature gets +0/+1 until end of turn."),
        )
}
