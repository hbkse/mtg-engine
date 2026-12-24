use crate::ids::PALACE_GUARD;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Palace Guard: This creature can block any number of creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PALACE_GUARD,
        "Palace Guard",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAnyNumber,
    }))
}
