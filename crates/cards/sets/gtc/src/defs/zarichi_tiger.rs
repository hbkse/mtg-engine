use crate::helpers::*;
use crate::ids::ZARICHI_TIGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Zarichi Tiger: {1}{W}, {T}: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZARICHI_TIGER, "Zarichi Tiger", "{3}{W}", &["Cat"], 2, 3).with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![],
            Effect::gain_life(2),
        )
        .with_text("{1}{W}, {T}: You gain 2 life."),
    )
}
