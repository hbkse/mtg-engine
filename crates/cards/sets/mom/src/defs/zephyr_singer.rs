use crate::helpers::*;
use crate::ids::ZEPHYR_SINGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Zephyr Singer: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying, vigilance
// When this creature enters, put a flying counter on each creature that convoked it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZEPHYR_SINGER,
        "Zephyr Singer",
        "{2}{U}{U}",
        &["Siren", "Pirate"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        // Rule 702.51c: those still on the battlefield.
        Ability::when_enters(put_counters(
            Objects::Matching(ObjectFilter::creature().convoked_source()),
            named("flying"),
            1,
        ))
        .with_text(
            "When this creature enters, put a flying counter on each creature that convoked it.",
        ),
    )
}
