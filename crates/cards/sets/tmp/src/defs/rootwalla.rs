use crate::helpers::*;
use crate::ids::ROOTWALLA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Rootwalla: {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROOTWALLA, "Rootwalla", "{2}{G}", &["Lizard"], 2, 2).with_ability(
        Ability::activated_once_per_turn(vec![mana("{1}{G}")], vec![], Effect::pump_self(2, 2))
            .with_text(
                "{1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
            ),
    )
}
