use crate::ids::DIRE_FLEET_RAVAGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dire Fleet Ravager: Menace, deathtouch
// When this creature enters, each player loses a third of their life, rounded up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIRE_FLEET_RAVAGER,
        "Dire Fleet Ravager",
        "{3}{B}{B}",
        &["Orc", "Pirate", "Wizard"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Menace, Keyword::Deathtouch])
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::LoseLife {
                player: PlayerRef::ThatPlayer,
                amount: Amount::DividedBy {
                    of: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                    divisor: 3,
                    round_up: true,
                },
            }),
        })
        .with_text(
            "When this creature enters, each player loses a third of their life, rounded up.",
        ),
    )
}
