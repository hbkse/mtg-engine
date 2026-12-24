use crate::helpers::*;
use crate::ids::LIEGE_OF_THE_HOLLOWS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;

// Liege of the Hollows: When this creature dies, each player may pay any amount of mana. Then each player creates a number of 1/1 green Squirrel creature tokens equal to the amount of mana they paid this way.
pub fn card() -> CardDefinition {
    // Scryfall has no token card for it.
    let pays = |payer, paid: &'static str| Effect::PayOrElse {
        payer,
        cost: ResolutionCost::ManaAnyNumberOfTimes(cost("{1}")),
        then: Some(Box::new(Effect::call_amount(paid, Amount::X))),
        otherwise: None,
    };
    let you = || pays(PlayerRef::Controller, "yours");
    let opponent = || pays(PlayerRef::EachOpponent, "theirs");
    CardDefinition::creature(
        LIEGE_OF_THE_HOLLOWS,
        "Liege of the Hollows",
        "{2}{G}{G}",
        &["Spirit"],
        3,
        4,
    )
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::call_amount("yours", Amount::Fixed(0)),
            Effect::call_amount("theirs", Amount::Fixed(0)),
            // Rule 101.4: the active player pays first.
            Effect::if_else(
                Condition::YourTurn,
                Effect::seq(vec![you(), opponent()]),
                Effect::seq(vec![opponent(), you()]),
            ),
            Effect::ForEachPlayer { players: PlayerRef::EachPlayer, effect: Box::new(Effect::CreateTokens {
                player: PlayerRef::ThatPlayer,
                token: Box::new(CardDefinition::creature_token(
                    "Squirrel",
                    &[Color::Green],
                    &["Squirrel"],
                    1,
                    1,
                )),
                count: Amount::IfElse {
                    condition: Box::new(Condition::SamePlayer(
                        PlayerRef::ThatPlayer,
                        PlayerRef::Controller,
                    )),
                    then: Box::new(Amount::named("yours")),
                    otherwise: Box::new(Amount::named("theirs")),
                },
                tapped: false,
                counters: vec![],
                attached_to: None,
            })},
        ]))
        .with_text("When this creature dies, each player may pay any amount of mana. Then each player creates a number of 1/1 green Squirrel creature tokens equal to the amount of mana they paid this way."),
    )
}
