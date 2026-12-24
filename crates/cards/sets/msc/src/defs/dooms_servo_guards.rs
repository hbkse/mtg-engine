use crate::ids::DOOMS_SERVO_GUARDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Doom's Servo-Guards: When this creature enters, you gain 2 life and mill two cards. (Put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMS_SERVO_GUARDS,
        "Doom's Servo-Guards",
        "{1}{B}",
        &["Robot", "Villain"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::gain_life(2),
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        ]))
        .with_text("When this creature enters, you gain 2 life and mill two cards."),
    )
}
