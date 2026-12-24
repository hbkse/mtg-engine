use crate::ids::WATCHER_IN_THE_WEB;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Watcher in the Web: Reach (This creature can block creatures with flying.)
// This creature can block an additional seven creatures each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHER_IN_THE_WEB,
        "Watcher in the Web",
        "{4}{G}",
        &["Spider"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    // Rule 509.1a.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(7),
    }))
}
