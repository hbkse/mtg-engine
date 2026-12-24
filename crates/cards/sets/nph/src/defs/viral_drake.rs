use crate::helpers::*;
use crate::ids::VIRAL_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Viral Drake: Flying
// Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// {3}{U}: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRAL_DRAKE,
        "Viral Drake",
        "{3}{U}",
        &["Phyrexian", "Drake"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Infect])
    .with_ability(
        Ability::activated(vec![mana("{3}{U}")], vec![], Effect::Proliferate)
            .with_text("{3}{U}: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
