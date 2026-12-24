use crate::ids::OUTLAND_BOAR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Outland Boar: This creature can't be blocked by creatures with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OUTLAND_BOAR, "Outland Boar", "{2}{R}{G}", &["Boar"], 4, 4)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
        }))
}
