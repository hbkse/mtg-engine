use crate::helpers::*;
use crate::ids::WHISPER_SQUAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Whisper Squad: {1}{B}: Search your library for a card named Whisper Squad, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHISPER_SQUAD, "Whisper Squad", "{B}", &["Human", "Soldier"], 1, 1)
    .with_ability(Ability::activated(
        vec![mana("{1}{B}")],
        vec![],
        Effect::search_library(ObjectFilter::card_in_library().named("Whisper Squad"), 1, CardDestination::BattlefieldTapped),
    )
    .with_text("{1}{B}: Search your library for a card named Whisper Squad, put it onto the battlefield tapped, then shuffle."))
}
