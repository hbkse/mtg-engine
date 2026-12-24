use crate::helpers::*;
use crate::ids::FRILLED_SANDWALLA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Frilled Sandwalla: {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRILLED_SANDWALLA,
        "Frilled Sandwalla",
        "{G}",
        &["Lizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_once_per_turn(vec![mana("{1}{G}")], vec![], Effect::pump_self(2, 2))
            .with_text(
                "{1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
            ),
    )
}
