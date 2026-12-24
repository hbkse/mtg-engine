use crate::ids::SPIRIT_SHACKLE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spirit Shackle: Enchant creature
// Whenever enchanted creature becomes tapped, put a -0/-2 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPIRIT_SHACKLE,
        "Spirit Shackle",
        "{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::power_toughness(0, -2),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever enchanted creature becomes tapped, put a -0/-2 counter on it."),
    )
}
