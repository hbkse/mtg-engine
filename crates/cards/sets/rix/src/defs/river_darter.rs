use crate::ids::RIVER_DARTER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// River Darter: This creature can't be blocked by Dinosaurs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIVER_DARTER,
        "River Darter",
        "{2}{U}",
        &["Merfolk", "Warrior"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Dinosaur")),
    }))
}
