use crate::ids::BLOODHAZE_WOLVERINE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Bloodhaze Wolverine: Whenever you draw your second card each turn, this creature gets +1/+1 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODHAZE_WOLVERINE,
        "Bloodhaze Wolverine",
        "{1}{R}",
        &["Wolverine"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 1),
                Effect::gain_keyword(Objects::This, FirstStrike),
            ]),
        )
        .with_text("Whenever you draw your second card each turn, this creature gets +1/+1 and gains first strike until end of turn."),
    )
}
