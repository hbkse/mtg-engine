use crate::ids::GAEAS_PROTECTOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Gaea's Protector: This creature must be blocked if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GAEAS_PROTECTOR,
        "Gaea's Protector",
        "{3}{G}",
        &["Elemental", "Warrior"],
        4,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::must_be_blocked_if_able(),
    }))
}
