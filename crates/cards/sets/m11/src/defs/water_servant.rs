use crate::helpers::*;
use crate::ids::WATER_SERVANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Water Servant: {U}: This creature gets +1/-1 until end of turn.
// {U}: This creature gets -1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATER_SERVANT,
        "Water Servant",
        "{2}{U}{U}",
        &["Elemental"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::pump_self(1, -1))
            .with_text("{U}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{U}")], vec![], Effect::pump_self(-1, 1))
            .with_text("{U}: This creature gets -1/+1 until end of turn."),
    )
}
