use crate::ids::COVERT_OPERATIVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Covert Operative: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COVERT_OPERATIVE,
        "Covert Operative",
        "{4}{U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
