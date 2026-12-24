use crate::helpers::*;
use crate::ids::SADDLE_OF_THE_CAVALIER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Saddle of the Cavalier: Equipped creature gets +3/+3 and can't be blocked by creatures with power 3 or less.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        SADDLE_OF_THE_CAVALIER,
        "Saddle of the Cavalier",
        "{2}{G}",
        "{3}",
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(3)),
    }))
}
