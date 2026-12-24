use crate::ids::SLITHERMUSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slithermuse: When this creature leaves the battlefield, choose an opponent. If that player has more cards in hand than you, draw cards equal to the difference.
// Evoke {3}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    let hand = |p: PlayerRef| Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::card_in_hand().owned_by(match p {
            PlayerRef::Controller => ControllerFilter::You,
            _ => ControllerFilter::Opponent,
        })),
        what: Aggregate::Count,
    };
    // max(0, theirs - mine) as the negated minimum of 0 and mine - theirs.
    let difference = Amount::Scaled(
        Box::new(Amount::Min(vec![
            Amount::Fixed(0),
            Amount::Minus(
                Box::new(hand(PlayerRef::Controller)),
                Box::new(hand(PlayerRef::EachOpponent)),
            ),
        ])),
        -1,
    );
    CardDefinition::creature(SLITHERMUSE, "Slithermuse", "{2}{U}{U}", &["Elemental"], 3, 3)
        .with_ability(
            // Two-player: the opponent is the only one to choose.
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: difference,
                },
            )
            .with_text("When this creature leaves the battlefield, choose an opponent. If that player has more cards in hand than you, draw cards equal to the difference."),
        )
        .evoke("{3}{U}")
}
