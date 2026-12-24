use crate::ids::BENTHIC_INFILTRATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Benthic Infiltrator: Devoid (This card has no color.)
// Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card of their library.)
// This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENTHIC_INFILTRATOR,
        "Benthic Infiltrator",
        "{2}{U}",
        &["Eldrazi", "Drone"],
        1,
        4,
    )
    .devoid()
    .with_ability(Ability::ingest())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
