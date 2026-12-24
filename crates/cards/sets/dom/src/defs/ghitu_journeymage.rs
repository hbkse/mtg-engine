use crate::helpers::*;
use crate::ids::GHITU_JOURNEYMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ghitu Journeymage: When this creature enters, if you control another Wizard, this creature deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHITU_JOURNEYMAGE,
        "Ghitu Journeymage",
        "{2}{R}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(
                ObjectFilter::permanent().subtype("Wizard").you_control().other(),
                1,
            ),
            vec![],
            damage_each_opponent(2),
        )
        .with_text("When this creature enters, if you control another Wizard, this creature deals 2 damage to each opponent."),
    )
}
