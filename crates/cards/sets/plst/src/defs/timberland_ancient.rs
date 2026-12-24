use crate::ids::TIMBERLAND_ANCIENT;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Reach, Trample},
};
use mtg_engine_core::card::CardDefinition;

// Timberland Ancient: Reach, trample
// Forestcycling {2} ({2}, Discard this card: Search your library for a Forest card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIMBERLAND_ANCIENT,
        "Timberland Ancient",
        "{4}{G}{G}",
        &["Treefolk"],
        6,
        5,
    )
    .with_keywords(&[Reach, Trample])
    .with_ability(Ability::typecycling("Forest", "{2}"))
}
