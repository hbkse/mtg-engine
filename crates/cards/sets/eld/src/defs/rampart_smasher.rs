use crate::ids::RAMPART_SMASHER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rampart Smasher: This creature can't be blocked by Knights or Walls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMPART_SMASHER,
        "Rampart Smasher",
        "{R/G}{R/G}{R/G}{R/G}",
        &["Giant"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::permanent().subtype("Knight").subtype("Wall"),
        ),
    }))
}
