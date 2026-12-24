use crate::helpers::*;
use crate::ids::ENRAGED_FLAMECASTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Enraged Flamecaster: Reach
// Whenever you cast a spell with mana value 4 or greater, this creature deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENRAGED_FLAMECASTER,
        "Enraged Flamecaster",
        "{2}{R}",
        &["Elemental", "Sorcerer"],
        3,
        2,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(4)),
            vec![],
            damage_each_opponent(2),
        )
        .with_text("Whenever you cast a spell with mana value 4 or greater, this creature deals 2 damage to each opponent."),
    )
}
