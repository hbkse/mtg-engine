use crate::helpers::*;
use crate::ids::FLOWSTONE_MAULER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flowstone Mauler: Trample
// {R}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWSTONE_MAULER,
        "Flowstone Mauler",
        "{4}{R}{R}",
        &["Beast"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, -1))
            .with_text("{R}: This creature gets +1/-1 until end of turn."),
    )
}
