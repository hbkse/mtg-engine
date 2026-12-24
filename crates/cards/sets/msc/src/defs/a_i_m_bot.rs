use crate::ids::A_I_M_BOT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// A.I.M. Bot: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        A_I_M_BOT,
        "A.I.M. Bot",
        "{2}{U}",
        &["Robot", "Villain"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
}
