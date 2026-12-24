use crate::helpers::*;
use crate::ids::FIREBRAND_ARCHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Firebrand Archer: Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREBRAND_ARCHER,
        "Firebrand Archer",
        "{1}{R}",
        &["Human", "Archer"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().not_type(Creature)),
            vec![],
            each_opponent_damage(1),
        )
        .with_text(
            "Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.",
        ),
    )
}
