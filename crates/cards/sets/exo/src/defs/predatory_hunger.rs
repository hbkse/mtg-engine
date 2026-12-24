use crate::helpers::*;
use crate::ids::PREDATORY_HUNGER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Predatory Hunger: Enchant creature
// Whenever an opponent casts a creature spell, put a +1/+1 counter on enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PREDATORY_HUNGER,
        "Predatory Hunger",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Opponent,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![],
            plus_one_counter(Objects::Attached),
        )
        .with_text("Whenever an opponent casts a creature spell, put a +1/+1 counter on enchanted creature."),
    )
}
