use crate::ids::OPPRESSIVE_RAYS;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Oppressive Rays: Enchant creature. Enchanted creature can't attack or
// block unless its controller pays {3}. Activated abilities of enchanted
// creature cost {3} more to activate.
pub fn card() -> CardDefinition {
    let three = || ManaCost::parse("{3}").unwrap();
    CardDefinition::aura(
        OPPRESSIVE_RAYS,
        "Oppressive Rays",
        "{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(ObjectFilter::attached(), Who::Any, three())
            .or_planeswalkers(),
    ))
    .with_ability(Ability::Static(StaticAbility::cost_to_block(
        ObjectFilter::attached(),
        three(),
    )))
    .with_ability(Ability::Static(StaticAbility::activation_cost_increase(
        ObjectFilter::attached(),
        "{3}",
    )))
}
