use crate::helpers::*;
use crate::ids::SPIRESIDE_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Spireside Infiltrator: Whenever this creature becomes tapped, it deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRESIDE_INFILTRATOR,
        "Spireside Infiltrator",
        "{2}{R}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            each_opponent_damage(1),
        )
        .with_text("Whenever this creature becomes tapped, it deals 1 damage to each opponent."),
    )
}
