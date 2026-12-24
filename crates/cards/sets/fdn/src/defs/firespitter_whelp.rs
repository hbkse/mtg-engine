use crate::helpers::*;
use crate::ids::FIRESPITTER_WHELP;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Firespitter Whelp: Flying. Whenever you cast a noncreature or Dragon spell, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRESPITTER_WHELP,
        "Firespitter Whelp",
        "{2}{R}",
        &["Dragon"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::you_cast(ObjectFilter::spell().any_of(vec![
            ObjectFilter::spell().not_type(Creature),
            ObjectFilter::spell().subtype("Dragon"),
        ])),
        vec![],
        each_opponent_damage(1),
    ).with_text("Whenever you cast a noncreature or Dragon spell, this creature deals 1 damage to each opponent."))
}
