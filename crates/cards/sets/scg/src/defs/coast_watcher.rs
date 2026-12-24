use crate::ids::COAST_WATCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Coast Watcher: Flying, protection from green
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COAST_WATCHER,
        "Coast Watcher",
        "{1}{U}",
        &["Bird", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
    ))
}
