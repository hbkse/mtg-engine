use crate::ids::ANURID_MURKDIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Anurid Murkdiver: Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANURID_MURKDIVER,
        "Anurid Murkdiver",
        "{4}{B}{B}",
        &["Zombie", "Frog", "Beast"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Swampwalk])
}
