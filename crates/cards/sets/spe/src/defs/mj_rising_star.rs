use crate::helpers::*;
use crate::ids::MJ_RISING_STAR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// MJ, Rising Star: Vigilance (Attacking doesn't cause this creature to tap.)
// Whenever you gain life, put a +1/+1 counter on MJ.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MJ_RISING_STAR,
        "MJ, Rising Star",
        "{2}{W}",
        &["Human", "Performer"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on MJ."),
    )
}
