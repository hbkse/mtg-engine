use crate::helpers::*;
use crate::ids::GIDEONS_AVENGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Gideon's Avenger: Whenever a creature an opponent controls becomes tapped, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIDEONS_AVENGER,
        "Gideon's Avenger",
        "{1}{W}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(opponents_creatures()),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever a creature an opponent controls becomes tapped, put a +1/+1 counter on this creature."),
    )
}
