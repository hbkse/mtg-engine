use crate::helpers::*;
use crate::ids::TREETOP_SCOUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Treetop Scout: This creature can't be blocked except by creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TREETOP_SCOUT,
        "Treetop Scout",
        "{G}",
        &["Elf", "Scout"],
        1,
        1,
    )
    .with_ability(restricted(
        ObjectFilter::attached_self(),
        Restriction::CantBeBlockedBy(ObjectFilter::creature().without_keyword(Keyword::Flying)),
    ))
}
