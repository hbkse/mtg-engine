use crate::helpers::*;
use crate::ids::AZIMAET_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Azimaet Drake: Flying
// {U}: This creature gets +1/+0 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AZIMAET_DRAKE, "Azimaet Drake", "{2}{U}", &["Drake"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated_once_per_turn(vec![mana("{U}")], vec![], Effect::pump_self(1, 0))
                .with_text("{U}: This creature gets +1/+0 until end of turn. Activate only once each turn."),
        )
}
