use crate::ids::MYSTERIOS_PHANTASM;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Mysterio's Phantasm: Flying, vigilance
// Whenever this creature attacks, mill a card. (Put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYSTERIOS_PHANTASM,
        "Mysterio's Phantasm",
        "{1}{U}",
        &["Illusion", "Villain"],
        1,
        3,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(
        Ability::when_attacks(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(1),
        })
        .with_text("Whenever this creature attacks, mill a card."),
    )
}
