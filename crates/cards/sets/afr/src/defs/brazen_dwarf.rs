use crate::helpers::*;
use crate::ids::BRAZEN_DWARF;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;

// Brazen Dwarf: Whenever you roll one or more dice, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAZEN_DWARF,
        "Brazen Dwarf",
        "{1}{R}",
        &["Dwarf", "Shaman"],
        1,
        3,
    )
    // Rules 706, 603.2c.
    .with_ability(
        Ability::triggered(
            Trigger::rolls_dice(Who::You),
            vec![],
            damage_each_opponent(1),
        )
        .with_text(
            "Whenever you roll one or more dice, this creature deals 1 damage to each opponent.",
        ),
    )
}
