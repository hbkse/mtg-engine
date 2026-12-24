use crate::ids::GAME_OF_CHAOS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Game of Chaos: Flip a coin. If you win the flip, you gain 1 life and target opponent loses 1 life, and you decide whether to flip again. If you lose the flip, you lose 1 life and that opponent gains 1 life, and that player decides whether to flip again. Double the life stakes with each flip.
pub fn card() -> CardDefinition {
    // X is the life at stake in this flip.
    let result = |winner: PlayerRef, loser: PlayerRef| {
        Effect::seq(vec![
            Effect::GainLife {
                player: winner,
                amount: Amount::X,
            },
            Effect::LoseLife {
                player: loser,
                amount: Amount::X,
            },
            Effect::SetX(Amount::Scaled(Box::new(Amount::X), 2)),
            // Rule 608.2d: the flip's winner decides, whoever decided last.
            Effect::ChosenBy {
                chooser: winner,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::RepeatProcess),
                }),
            },
        ])
    };
    let (you, opponent) = (PlayerRef::Controller, PlayerRef::Target(0));
    CardDefinition::sorcery(GAME_OF_CHAOS, "Game of Chaos", "{R}{R}{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::SetX(Amount::Fixed(1)),
            Effect::Process(Box::new(Effect::flip_coin(
                Some(result(you, opponent)),
                Some(result(opponent, you)),
            ))),
        ]),
    )
}
