use crate::ids::STONE_SPIRIT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stone Spirit: This creature can't be blocked by creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONE_SPIRIT,
        "Stone Spirit",
        "{4}{R}",
        &["Elemental", "Spirit"],
        4,
        3,
    )
    // Rule 509.1b.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().with_keyword(Flying)),
    }))
}
