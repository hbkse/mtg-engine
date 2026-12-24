use crate::helpers::*;
use crate::ids::SHAMBLING_STRIDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shambling Strider: {R}{G}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAMBLING_STRIDER,
        "Shambling Strider",
        "{4}{G}{G}",
        &["Yeti"],
        5,
        5,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}{G}")], vec![], Effect::pump_self(1, -1))
            .with_text("{R}{G}: This creature gets +1/-1 until end of turn."),
    )
}
