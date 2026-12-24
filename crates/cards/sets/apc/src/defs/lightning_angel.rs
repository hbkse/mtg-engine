use crate::ids::LIGHTNING_ANGEL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Lightning Angel: Flying, vigilance, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_ANGEL,
        "Lightning Angel",
        "{1}{U}{R}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Haste])
}
