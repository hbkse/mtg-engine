use crate::helpers::*;
use crate::ids::ZIMONE_AND_DINA;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zimone and Dina: Whenever you draw your second card each turn, target opponent loses 2 life and you gain 2 life.
// {T}, Sacrifice another creature: Draw a card. You may put a land card from your hand onto the battlefield tapped. If you control eight or more lands, repeat this process once.
pub fn card() -> CardDefinition {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    let process = || {
        Effect::seq(vec![
            Effect::draw(1),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .you_own()
                    .with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ])
    };
    CardDefinition::creature(
        ZIMONE_AND_DINA,
        "Zimone and Dina",
        "{B}{G}{U}",
        &["Human", "Dryad"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(2),
                },
                Effect::gain_life(2),
            ]),
        )
        .with_text("Whenever you draw your second card each turn, target opponent loses 2 life and you gain 2 life."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::seq(vec![
                process(),
                // Rule 608.2c: "repeat this process once" if they control
                // eight or more lands by now.
                Effect::when(control_at_least(lands(), 8), process()),
            ]),
        )
        .with_text("{T}, Sacrifice another creature: Draw a card. You may put a land card from your hand onto the battlefield tapped. If you control eight or more lands, repeat this process once."),
    )
}
