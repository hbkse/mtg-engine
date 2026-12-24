use crate::ids::BALDUVIAN_WAR_MAKERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Balduvian War-Makers: Haste
// Rampage 1 (Whenever this creature becomes blocked, it gets +1/+1 until end of turn for each creature blocking it beyond the first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALDUVIAN_WAR_MAKERS,
        "Balduvian War-Makers",
        "{4}{R}",
        &["Human", "Barbarian"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::rampage(1))
}
