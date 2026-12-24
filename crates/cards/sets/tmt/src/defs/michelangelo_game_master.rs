use crate::helpers::*;
use crate::ids::MICHELANGELO_GAME_MASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Michelangelo, Game Master: Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, put a +1/+1 counter on Michelangelo.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MICHELANGELO_GAME_MASTER,
        "Michelangelo, Game Master",
        "{2}{G}",
        &["Mutant", "Ninja", "Turtle"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            disappear(),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, put a +1/+1 counter on Michelangelo."),
    )
}
