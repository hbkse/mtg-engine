use crate::ids::SHEPHERDING_SPIRITS;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;

// Shepherding Spirits: Flying
// Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEPHERDING_SPIRITS,
        "Shepherding Spirits",
        "{4}{W}{W}",
        &["Spirit"],
        4,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::typecycling("Plains", "{2}"))
}
