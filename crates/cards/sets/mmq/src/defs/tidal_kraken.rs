use crate::ids::TIDAL_KRAKEN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Tidal Kraken: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDAL_KRAKEN,
        "Tidal Kraken",
        "{5}{U}{U}{U}",
        &["Kraken"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
