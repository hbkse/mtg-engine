use crate::ids::BITING_TETHER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Biting Tether: Enchant creature
// You control enchanted creature.
// At the beginning of your upkeep, put a -1/-1 counter on enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BITING_TETHER,
        "Biting Tether",
        "{4}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PutCounters {
                on: Objects::Attached,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("At the beginning of your upkeep, put a -1/-1 counter on enchanted creature."),
    )
}
