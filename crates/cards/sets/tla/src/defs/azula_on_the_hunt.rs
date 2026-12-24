use crate::helpers::*;
use crate::ids::AZULA_ON_THE_HUNT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Azula, On the Hunt: Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
// Whenever Azula attacks, you lose 1 life and create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZULA_ON_THE_HUNT,
        "Azula, On the Hunt",
        "{3}{B}",
        &["Human", "Noble"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::firebending(2))
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
            create_clue(),
        ]))
        .with_text("Whenever Azula attacks, you lose 1 life and create a Clue token."),
    )
}
