use crate::ids::PLASMA_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Plasma Elemental: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLASMA_ELEMENTAL,
        "Plasma Elemental",
        "{5}{U}",
        &["Elemental"],
        4,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
