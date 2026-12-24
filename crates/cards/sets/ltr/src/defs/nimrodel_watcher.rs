use crate::ids::NIMRODEL_WATCHER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Nimrodel Watcher: Whenever you scry, this creature gets +1/+0 until end of turn and can't be blocked this turn. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIMRODEL_WATCHER,
        "Nimrodel Watcher",
        "{1}{U}",
        &["Elf", "Scout"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::scries(Who::You),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever you scry, this creature gets +1/+0 until end of turn and can't be blocked this turn. This ability triggers only once each turn."),
    )
}
