use crate::helpers::*;
use crate::ids::TORTURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Torture: Enchant creature
// {1}{B}: Put a -1/-1 counter on enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(TORTURE, "Torture", "{B}", ObjectFilter::creature()).with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::PutCounters {
                on: Objects::Attached,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{1}{B}: Put a -1/-1 counter on enchanted creature."),
    )
}
