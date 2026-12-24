use crate::helpers::*;
use crate::ids::FURNACE_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Furnace Spirit: Haste
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURNACE_SPIRIT,
        "Furnace Spirit",
        "{2}{R}",
        &["Spirit"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
