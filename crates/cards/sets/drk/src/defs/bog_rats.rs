use crate::ids::BOG_RATS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bog Rats: This creature can't be blocked by Walls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOG_RATS, "Bog Rats", "{B}", &["Rat"], 1, 1).with_ability(
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Wall")),
        }),
    )
}
