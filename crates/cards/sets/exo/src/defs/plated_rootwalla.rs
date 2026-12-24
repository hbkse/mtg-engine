use crate::helpers::*;
use crate::ids::PLATED_ROOTWALLA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Plated Rootwalla: {2}{G}: This creature gets +3/+3 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLATED_ROOTWALLA,
        "Plated Rootwalla",
        "{4}{G}",
        &["Lizard"],
        3,
        3,
    )
    .with_ability(
        Ability::activated_once_per_turn(vec![mana("{2}{G}")], vec![], Effect::pump_self(3, 3))
            .with_text(
                "{2}{G}: This creature gets +3/+3 until end of turn. Activate only once each turn.",
            ),
    )
}
