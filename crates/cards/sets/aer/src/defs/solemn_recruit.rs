use crate::helpers::*;
use crate::ids::SOLEMN_RECRUIT;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Solemn Recruit: Double strike
// Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLEMN_RECRUIT,
        "Solemn Recruit",
        "{1}{W}{W}",
        &["Dwarf", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[DoubleStrike])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            revolt(),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Revolt — At the beginning of your end step, if a permanent left the battlefield under your control this turn, put a +1/+1 counter on this creature."),
    )
}
