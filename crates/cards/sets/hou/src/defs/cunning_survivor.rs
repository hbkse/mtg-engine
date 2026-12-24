use crate::ids::CUNNING_SURVIVOR;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};

// Cunning Survivor: Whenever you cycle or discard a card, this creature gets +1/+0 until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUNNING_SURVIVOR,
        "Cunning Survivor",
        "{1}{U}",
        &["Human", "Warrior"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::discards(Who::You),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever you cycle or discard a card, this creature gets +1/+0 until end of turn and can't be blocked this turn."),
    )
}
