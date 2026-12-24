use crate::helpers::*;
use crate::ids::DEVOTED_DUELIST;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Devoted Duelist: Haste
// Flurry — Whenever you cast your second spell each turn, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOTED_DUELIST,
        "Devoted Duelist",
        "{1}{R}",
        &["Goblin", "Monk"],
        2,
        1,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Flurry — Whenever you cast your second spell each turn, this creature deals 1 damage to each opponent."),
    )
}
