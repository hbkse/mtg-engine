use crate::ids::DALKOVAN_PACKBEASTS;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance};
use mtg_engine_core::card::CardDefinition;

// Dalkovan Packbeasts: Vigilance
// Mobilize 3 (Whenever this creature attacks, create three tapped and attacking 1/1 red Warrior creature tokens. Sacrifice them at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DALKOVAN_PACKBEASTS,
        "Dalkovan Packbeasts",
        "{2}{W}",
        &["Ox"],
        0,
        4,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::mobilize(3))
}
