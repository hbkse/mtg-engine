use crate::ids::MIRRI_CAT_WARRIOR;
use mtg_engine_core::ability::Keyword::{FirstStrike, Forestwalk, Vigilance};
use mtg_engine_core::card::CardDefinition;

// Mirri, Cat Warrior: First strike, forestwalk, vigilance (This creature deals combat damage before creatures without first strike, it can't be blocked as long as defending player controls a Forest, and attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIRRI_CAT_WARRIOR,
        "Mirri, Cat Warrior",
        "{1}{G}{G}",
        &["Cat", "Warrior"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[FirstStrike, Forestwalk, Vigilance])
}
