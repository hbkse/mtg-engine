use crate::helpers::*;
use crate::ids::FIRE_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fire Drake: Flying
// {R}: This creature gets +1/+0 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIRE_DRAKE, "Fire Drake", "{1}{R}{R}", &["Drake"], 1, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated_once_per_turn(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
                .with_text(
                    "{R}: This creature gets +1/+0 until end of turn. Activate only once each turn.",
                ),
        )
}
