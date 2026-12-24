use crate::helpers::*;
use crate::ids::BOGGART_CURSECRAFTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Boggart Cursecrafter: Deathtouch
// Whenever another Goblin you control dies, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOGGART_CURSECRAFTER,
        "Boggart Cursecrafter",
        "{B}{R}",
        &["Goblin", "Warlock"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().you_control().subtype("Goblin").other()),
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Whenever another Goblin you control dies, this creature deals 1 damage to each opponent."),
    )
}
