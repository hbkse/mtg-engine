use crate::ids::DEATH_GREETERS_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Death-Greeter's Champion: Dash {3}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
// Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Double strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATH_GREETERS_CHAMPION,
        "Death-Greeter's Champion",
        "{2}{R}",
        &["Human", "Warrior"],
        2,
        1,
    )
    .dash("{3}{R}")
    .with_backup(1, vec![Ability::Keyword(Keyword::DoubleStrike)])
}
