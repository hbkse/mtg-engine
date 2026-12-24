use crate::ids::CRAGSMASHER_YETI;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;

// Cragsmasher Yeti: Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it, put it into your hand, then shuffle.)
// Backup 2 (When this creature enters, put two +1/+1 counters on target creature. If that's another creature, it gains the following ability until end of turn.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAGSMASHER_YETI,
        "Cragsmasher Yeti",
        "{4}{R}{R}",
        &["Yeti"],
        4,
        2,
    )
    .with_ability(Ability::typecycling("Mountain", "{2}"))
    .with_backup(2, vec![Ability::Keyword(Trample)])
}
