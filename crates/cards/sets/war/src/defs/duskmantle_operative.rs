use crate::ids::DUSKMANTLE_OPERATIVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Duskmantle Operative: This creature can't be blocked by creatures with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSKMANTLE_OPERATIVE,
        "Duskmantle Operative",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(4)),
    }))
}
