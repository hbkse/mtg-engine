use crate::ids::KURN_SON_OF_MOGH;
use mtg_engine_core::ability::{Ability, Keyword, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};

// Kurn, Son of Mogh: Deathtouch
// Battlefront — Whenever Kurn attacks, you draw X cards and lose X life, where X is the number of opponents you attacked this turn.
pub fn card() -> CardDefinition {
    // Rule 508.1b: opponents you declared an attacker against, not only
    // planeswalkers they control or battles they protect (ruling).
    let opponents_attacked = || Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::Happened {
            event: EventFilter::attacked(Who::You)
                .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
            window: Window::ThisTurn,
        }),
    };
    CardDefinition::creature(
        KURN_SON_OF_MOGH,
        "Kurn, Son of Mogh",
        "{2}{B}",
        &["Klingon", "Warrior", "Officer"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: opponents_attacked(),
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: opponents_attacked(),
            },
        ]))
        .with_text("Battlefront — Whenever Kurn attacks, you draw X cards and lose X life, where X is the number of opponents you attacked this turn."),
    )
}
