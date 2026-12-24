use crate::helpers::*;
use crate::ids::OGRE_BATTLEDRIVER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Ogre Battledriver: Whenever another creature you control enters, that creature gets +2/+0 and gains haste until end of turn. (It can attack and {T} this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_BATTLEDRIVER,
        "Ogre Battledriver",
        "{2}{R}{R}",
        &["Ogre", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            pump_and_grant(Objects::Triggering, 2, 0, Haste),
        )
        .with_text("Whenever another creature you control enters, that creature gets +2/+0 and gains haste until end of turn."),
    )
}
