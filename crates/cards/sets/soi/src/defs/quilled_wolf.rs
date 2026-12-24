use crate::helpers::*;
use crate::ids::QUILLED_WOLF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Quilled Wolf: {5}{G}: This creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUILLED_WOLF, "Quilled Wolf", "{1}{G}", &["Wolf"], 2, 2).with_ability(
        Ability::activated(vec![mana("{5}{G}")], vec![], Effect::pump_self(4, 4))
            .with_text("{5}{G}: This creature gets +4/+4 until end of turn."),
    )
}
