use crate::ids::JACE_WIELDER_OF_MYSTERIES;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jace, Wielder of Mysteries: If you would draw a card while your library has no cards in it, you win the game instead.
// +1: Target player mills two cards. Draw a card.
// −8: Draw seven cards. Then if your library has no cards in it, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        JACE_WIELDER_OF_MYSTERIES,
        "Jace, Wielder of Mysteries",
        "{1}{U}{U}{U}",
        "Jace",
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: Some(Condition::AmountEquals {
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::card_in_library().you_control()),
                    what: Aggregate::Count,
                },
                n: 0,
            }),
            already_drawn: 0,
        },
        // Rule 104.2b: an effect says its controller wins.
        instead: Instead::WinTheGame,
    }))
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                Effect::draw(1),
            ]),
        )
        .with_text("+1: Target player mills two cards. Draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -8,
            vec![],
            Effect::seq(vec![
                Effect::draw(7),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::Aggregate {
                            over: Objects::Matching(ObjectFilter::card_in_library().you_control()),
                            what: Aggregate::Count,
                        },
                        n: 0,
                    },
                    // Rule 104.3a / 104.2a: in a two-player game the opponent loses.
                    Effect::win_the_game(),
                ),
            ]),
        )
        .with_text(
            "−8: Draw seven cards. Then if your library has no cards in it, you win the game.",
        ),
    )
}
