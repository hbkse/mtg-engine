use crate::ids::YARGLE_GOLIATH_OF_OTARIA;
use mtg_engine_core::card::CardDefinition;

// Yargle, Goliath of Otaria: (no rules text)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YARGLE_GOLIATH_OF_OTARIA,
        "Yargle, Goliath of Otaria",
        "{4}{U}",
        &["Frog", "Spirit"],
        3,
        9,
    )
    .legendary()
}
