use crate::helpers::*;
use crate::ids::HENCHFIEND_OF_UKOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Henchfiend of Ukor: Haste
// Echo {1}{B} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// {B/R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HENCHFIEND_OF_UKOR,
        "Henchfiend of Ukor",
        "{3}{R}",
        &["Ogre"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::echo("{1}{B}"))
    .with_ability(
        Ability::activated(vec![mana("{B/R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{B/R}: This creature gets +1/+0 until end of turn."),
    )
}
