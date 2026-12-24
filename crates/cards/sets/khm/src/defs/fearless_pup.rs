use crate::helpers::*;
use crate::ids::FEARLESS_PUP;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fearless Pup: First strike
// Boast — {2}{R}: This creature gets +2/+0 until end of turn. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FEARLESS_PUP, "Fearless Pup", "{R}", &["Wolf"], 1, 1)
        .with_keywords(&[FirstStrike])
        .with_ability(
            Ability::boast(vec![mana("{2}{R}")], vec![], Effect::pump_self(2, 0))
                .with_text("Boast — {2}{R}: This creature gets +2/+0 until end of turn."),
        )
}
