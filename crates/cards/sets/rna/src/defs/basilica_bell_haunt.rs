use crate::ids::BASILICA_BELL_HAUNT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Basilica Bell-Haunt: When this creature enters, each opponent discards a card and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASILICA_BELL_HAUNT,
        "Basilica Bell-Haunt",
        "{W}{W}{B}{B}",
        &["Spirit"],
        3,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::EachOpponent,
                count: Some(Amount::Fixed(1)),
            },
            Effect::gain_life(3),
        ]))
        .with_text("When this creature enters, each opponent discards a card and you gain 3 life."),
    )
}
