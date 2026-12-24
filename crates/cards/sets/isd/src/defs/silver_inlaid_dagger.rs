use crate::ids::SILVER_INLAID_DAGGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Silver-Inlaid Dagger: Equipped creature gets +2/+0.
// As long as equipped creature is a Human, it gets an additional +1/+0.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SILVER_INLAID_DAGGER, "Silver-Inlaid Dagger", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::anthem(
            ObjectFilter::attached().subtype("Human"),
            1,
            0,
        ))
}
