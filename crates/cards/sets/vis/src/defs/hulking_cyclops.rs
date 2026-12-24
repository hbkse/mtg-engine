use crate::ids::HULKING_CYCLOPS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Hulking Cyclops: This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULKING_CYCLOPS,
        "Hulking Cyclops",
        "{3}{R}{R}",
        &["Cyclops"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
