use crate::ids::TIMESIFTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Timesifter: At the beginning of each upkeep, each player exiles the top card of their library. The player who exiled the card with the greatest mana value takes an extra turn after this one. If two or more players' cards are tied for greatest, the tied players repeat this process until the tie is broken.
pub fn card() -> CardDefinition {
    // A player's score: 1 more than their card's mana value (0 for a land,
    // rule 202.3b), or 0 for a player who exiled none.
    let score = |who: ControllerFilter| {
        let theirs = || {
            Objects::Matching(
                ObjectFilter::card_in_exile()
                    .owned_by(who)
                    .among(Objects::named("exiled")),
            )
        };
        Amount::Minus(
            Box::new(Amount::Aggregate {
                over: theirs(),
                what: Aggregate::TotalManaValue,
            }),
            Box::new(Amount::Scaled(
                Box::new(Amount::Aggregate {
                    over: theirs(),
                    what: Aggregate::Count,
                }),
                -1,
            )),
        )
    };
    let ahead = |a: ControllerFilter, b: ControllerFilter| Condition::AmountAtLeast {
        amount: Amount::Minus(Box::new(score(a)), Box::new(score(b))),
        n: 1,
    };
    let (you, opponent) = (ControllerFilter::You, ControllerFilter::Opponent);
    let turn = |player| Effect::ExtraTurn {
        player,
        rules: vec![],
    };
    CardDefinition::artifact(TIMESIFTER, "Timesifter", "{5}")
.with_ability(Ability::triggered(
    Trigger::step_begins(Step::Upkeep, Who::Any),
    vec![],
    Effect::Process(Box::new(Effect::seq(vec![
        Effect::exile(Objects::TopOfLibrary {
            of: PlayerRef::EachPlayer,
            count: Box::new(Amount::Fixed(1)),
        })
        .named("exiled"),
        Effect::if_else(
            ahead(you, opponent),
            turn(PlayerRef::Controller),
            Effect::if_else(
                ahead(opponent, you),
                turn(PlayerRef::EachOpponent),
                // Tied, unless neither exiled a card.
                Effect::when(
                    Condition::AmountAtLeast { amount: score(you), n: 1 },
                    Effect::RepeatProcess,
                ),
            ),
        ),
    ]))),
).with_text("At the beginning of each upkeep, each player exiles the top card of their library. The player who exiled the card with the greatest mana value takes an extra turn after this one. If two or more players' cards are tied for greatest, the tied players repeat this process until the tie is broken."))
}
