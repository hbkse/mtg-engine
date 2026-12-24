use crate::helpers::*;
use crate::ids::SEEDGLAIVE_MENTOR;
use mtg_engine_core::ability::Keyword::{Haste, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Seedglaive Mentor: Vigilance, haste
// Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEDGLAIVE_MENTOR,
        "Seedglaive Mentor",
        "{1}{R}{W}",
        &["Mouse", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Vigilance, Haste])
    .with_ability(valiant(
        vec![],
        plus_one_counter(Objects::This),
        "Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, put a +1/+1 counter on it.",
    ))
}
