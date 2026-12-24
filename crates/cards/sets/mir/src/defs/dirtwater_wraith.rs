use crate::helpers::*;
use crate::ids::DIRTWATER_WRAITH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dirtwater Wraith: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
// {B}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRTWATER_WRAITH,
        "Dirtwater Wraith",
        "{3}{B}",
        &["Wraith"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Swampwalk])
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 0))
            .with_text("{B}: This creature gets +1/+0 until end of turn."),
    )
}
