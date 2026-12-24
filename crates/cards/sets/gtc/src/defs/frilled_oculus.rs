use crate::helpers::*;
use crate::ids::FRILLED_OCULUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Frilled Oculus: {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRILLED_OCULUS,
        "Frilled Oculus",
        "{1}{U}",
        &["Homunculus"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{G}")], vec![], Effect::pump_self(2, 2))
            .activate_only_once_each_turn()
            .with_text(
                "{1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
            ),
    )
}
