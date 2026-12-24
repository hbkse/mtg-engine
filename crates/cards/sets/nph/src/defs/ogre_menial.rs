use crate::helpers::*;
use crate::ids::OGRE_MENIAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ogre Menial: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_MENIAL,
        "Ogre Menial",
        "{3}{R}",
        &["Phyrexian", "Ogre"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
