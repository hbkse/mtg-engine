use crate::helpers::*;
use crate::ids::KRASIS_INCUBATION;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Krasis Incubation: Enchant creature
// Enchanted creature can't attack or block, and its activated abilities can't be activated.
// {1}{G}{U}, Return this Aura to its owner's hand: Put two +1/+1 counters on enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KRASIS_INCUBATION,
        "Krasis Incubation",
        "{2}{G}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::cant_be_activated(
        ObjectFilter::attached(),
    )))
    .with_ability(
        // Returning the Aura is a cost (rule 118.3): the counters go on the
        // creature it was attached to.
        Ability::activated(
            vec![mana("{1}{G}{U}"), Cost::ReturnThisToHand],
            vec![],
            plus_one(Objects::Attached, 2),
        )
        .with_text("{1}{G}{U}, Return this Aura to its owner's hand: Put two +1/+1 counters on enchanted creature."),
    )
}
