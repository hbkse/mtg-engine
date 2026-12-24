use crate::ids::MISTHOOF_KIRIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Misthoof Kirin: Flying, vigilance / Megamorph {1}{W}
pub fn card() -> CardDefinition {
    CardDefinition::creature(MISTHOOF_KIRIN, "Misthoof Kirin", "{2}{W}", &["Kirin"], 2, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(Ability::megamorph("{1}{W}"))
}
