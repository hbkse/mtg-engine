use crate::helpers::*;
use crate::ids::SEA_SPIRIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sea Spirit: {U}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEA_SPIRIT,
        "Sea Spirit",
        "{4}{U}",
        &["Elemental", "Spirit"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::pump_self(1, 0))
            .with_text("{U}: This creature gets +1/+0 until end of turn."),
    )
}
