use crate::helpers::*;
use crate::ids::WERNOG_RIDERS_CHAPLAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Wernog, Rider's Chaplain: When Wernog, Rider's Chaplain enters or leaves the battlefield, each opponent may investigate. Each opponent who doesn't loses 1 life. You investigate X times, where X is one plus the number of opponents who investigated this way.
// Partner—Friends forever (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    // "Investigated this way": as this resolves.
    let investigated = || Condition::Happened {
        event: EventFilter::new(EventKind::Investigated)
            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
        window: Window::ThisResolution,
    };
    CardDefinition::creature(WERNOG_RIDERS_CHAPLAIN, "Wernog, Rider's Chaplain", "{W}{B}", &["Human"], 1, 2)
        .legendary()
        .with_keywords(&[Keyword::Partner])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
                vec![],
                Effect::seq(vec![
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::Optional {
                            effect: Box::new(Effect::investigate_by(
                                PlayerRef::ThatPlayer,
                                Amount::Fixed(1),
                            )),
                        }),
                    },
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::when(
                            Condition::Not(Box::new(investigated())),
                            Effect::LoseLife {
                                player: PlayerRef::ThatPlayer,
                                amount: Amount::Fixed(1),
                            },
                        )),
                    },
                    Effect::investigate_by(
                        PlayerRef::Controller,
                        Amount::Plus(
                            Box::new(Amount::CountPlayers {
                                players: PlayerRef::EachOpponent,
                                condition: Box::new(investigated()),
                            }),
                            1,
                        ),
                    ),
                ]),
            )
            .with_text("When Wernog, Rider's Chaplain enters or leaves the battlefield, each opponent may investigate. Each opponent who doesn't loses 1 life. You investigate X times, where X is one plus the number of opponents who investigated this way."),
        )
}
