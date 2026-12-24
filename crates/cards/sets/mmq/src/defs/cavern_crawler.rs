use crate::helpers::*;
use crate::ids::CAVERN_CRAWLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cavern Crawler: Mountainwalk
// {R}: This creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVERN_CRAWLER,
        "Cavern Crawler",
        "{2}{R}",
        &["Insect"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Mountainwalk])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, -1))
            .with_text("{R}: This creature gets +1/-1 until end of turn."),
    )
}
