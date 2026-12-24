use crate::helpers::*;
use crate::ids::REAVER_TITAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Reaver Titan: Void Shields — Protection from mana value 3 or less
// Gatling Blaster — Whenever this Vehicle attacks, it deals 5 damage to each opponent.
// Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(REAVER_TITAN, "Reaver Titan", "{7}")
        .with_subtypes(&["Vehicle"])
        .with_pt(10, 10)
        // Rule 702.16.
        .with_ability(Ability::ProtectionFrom(
            ObjectFilter::in_zone(FilterZone::Any).max_mana_value(3),
        ))
        .with_ability(
            Ability::triggered(Trigger::this_attacks(), vec![], damage_each_opponent(5))
                .with_text("Gatling Blaster — Whenever this Vehicle attacks, it deals 5 damage to each opponent."),
        )
        .with_ability(Ability::crew(4))
}
