use crate::ids::TWO_HEADED_GIANT_OF_FORIYS;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Two-Headed Giant of Foriys: Trample. This creature can block an additional creature each combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWO_HEADED_GIANT_OF_FORIYS,
        "Two-Headed Giant of Foriys",
        "{4}{R}",
        &["Giant"],
        4,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
}
