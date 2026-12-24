use crate::helpers::*;
use crate::ids::SIREN_OF_THE_SILENT_SONG;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Siren of the Silent Song: Flying
// Inspired — Whenever this creature becomes untapped, each opponent discards a card, then each opponent mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIREN_OF_THE_SILENT_SONG,
        "Siren of the Silent Song",
        "{1}{U}{B}",
        &["Zombie", "Siren"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::seq(vec![
                discard_for(1, PlayerRef::EachOpponent),
                Effect::Mill {
                    player: PlayerRef::EachOpponent,
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("Inspired — Whenever this creature becomes untapped, each opponent discards a card, then each opponent mills a card."),
    )
}
