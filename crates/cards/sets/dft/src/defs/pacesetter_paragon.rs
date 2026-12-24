use crate::helpers::*;
use crate::ids::PACESETTER_PARAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Pacesetter Paragon: Exhaust — {2}{R}: Put a +1/+1 counter on this creature. It gains double strike until end of turn. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PACESETTER_PARAGON,
        "Pacesetter Paragon",
        "{2}{R}",
        &["Human", "Pilot"],
        2,
        3,
    )
    .with_ability(
        Ability::exhaust(
            vec![mana("{2}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::gain_keyword(Objects::This, Keyword::DoubleStrike),
            ]),
            false,
        )
        .with_text("Exhaust — {2}{R}: Put a +1/+1 counter on this creature. It gains double strike until end of turn."),
    )
}
