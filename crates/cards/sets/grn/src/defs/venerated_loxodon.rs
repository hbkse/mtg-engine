use crate::helpers::*;
use crate::ids::VENERATED_LOXODON;
use mtg_engine_core::ability::{Ability, Keyword::Convoke};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Venerated Loxodon: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// When this creature enters, put a +1/+1 counter on each creature that convoked it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENERATED_LOXODON,
        "Venerated Loxodon",
        "{4}{W}",
        &["Elephant", "Cleric"],
        4,
        4,
    )
    .with_keywords(&[Convoke])
    .with_ability(
        // Rule 702.51c: every creature that convoked it, as it is now.
        Ability::when_enters(plus_one_counter(Objects::Matching(
            ObjectFilter::creature().convoked_source(),
        )))
        .with_text(
            "When this creature enters, put a +1/+1 counter on each creature that convoked it.",
        ),
    )
}
