use crate::helpers::*;
use crate::ids::DUNGEON_SHADE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dungeon Shade: Flying
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUNGEON_SHADE,
        "Dungeon Shade",
        "{3}{B}",
        &["Shade", "Spirit"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
