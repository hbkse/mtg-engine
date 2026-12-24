use crate::ids::OTTER_PENGUIN;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Otter-Penguin: Whenever you draw your second card each turn, this creature gets +1/+2 until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OTTER_PENGUIN,
        "Otter-Penguin",
        "{1}{U}",
        &["Otter", "Bird"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 2),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever you draw your second card each turn, this creature gets +1/+2 until end of turn and can't be blocked this turn."),
    )
}
