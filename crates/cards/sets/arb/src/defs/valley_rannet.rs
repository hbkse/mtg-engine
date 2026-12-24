use crate::ids::VALLEY_RANNET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Valley Rannet: Mountaincycling {2}, forestcycling {2} ({2}, Discard this card: Search your library for a Mountain or Forest card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALLEY_RANNET,
        "Valley Rannet",
        "{4}{R}{G}",
        &["Beast"],
        6,
        3,
    )
    .with_ability(Ability::typecycling("Mountain", "{2}"))
    .with_ability(Ability::typecycling("Forest", "{2}"))
}
