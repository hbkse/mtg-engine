use crate::helpers::*;
use crate::ids::FLAME_SPIRIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flame Spirit: {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAME_SPIRIT,
        "Flame Spirit",
        "{4}{R}",
        &["Elemental", "Spirit"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
