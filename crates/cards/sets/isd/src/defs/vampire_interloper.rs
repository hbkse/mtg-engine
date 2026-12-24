use crate::ids::VAMPIRE_INTERLOPER;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vampire Interloper: Flying. This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_INTERLOPER,
        "Vampire Interloper",
        "{1}{B}",
        &["Vampire", "Scout"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
