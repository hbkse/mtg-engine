use crate::ids::GHOST_SPECTRAL_SABOTEUR;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ghost, Spectral Saboteur: Flash
// Intangibility — Ghost can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOST_SPECTRAL_SABOTEUR,
        "Ghost, Spectral Saboteur",
        "{2}{U/B}",
        &["Human", "Rogue", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
