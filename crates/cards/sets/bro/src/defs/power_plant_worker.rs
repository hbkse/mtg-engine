use crate::helpers::*;
use crate::ids::POWER_PLANT_WORKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Power Plant Worker: {3}: This creature gets +2/+2 until end of turn. If you control creatures named Mine Worker and Tower Worker, put two +1/+1 counters on this creature instead. Activate only once each turn.
pub fn card() -> CardDefinition {
    let named = |name: &str| you_control_one(ObjectFilter::creature().named(name).you_control());
    CardDefinition::creature(
        POWER_PLANT_WORKER,
        "Power Plant Worker",
        "{5}",
        &["Assembly-Worker"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated_once_per_turn(
            vec![mana("{3}")],
            vec![],
            Effect::if_else(
                Condition::All(vec![named("Mine Worker"), named("Tower Worker")]),
                plus_one(Objects::This, 2),
                Effect::pump_self(2, 2),
            ),
        )
        .with_text("{3}: This creature gets +2/+2 until end of turn. If you control creatures named Mine Worker and Tower Worker, put two +1/+1 counters on this creature instead. Activate only once each turn."),
    )
}
