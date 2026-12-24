use crate::helpers::*;
use crate::ids::KIORA_THE_CRASHING_WAVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kiora, the Crashing Wave: +1: Until your next turn, prevent all damage that would be dealt to and dealt by target permanent an opponent controls.
// −1: Draw a card. You may play an additional land this turn.
// −5: You get an emblem with "At the beginning of your end step, create a 9/9 blue Kraken creature token."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KIORA_THE_CRASHING_WAVE,
        "Kiora, the Crashing Wave",
        "{2}{G}{U}",
        "Kiora",
        2,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::object(
                ObjectFilter::permanent().opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::call("remembered", Objects::Target(0)),
                Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                    Ability::Static(StaticAbility::Prevent {
                        then: None,
                        combat: None,
                        to: Some(ObjectFilter::permanent().among(Objects::named("remembered"))),
                        from: None,
                        to_player: None,
                        amount: Default::default(),
                    }),
                    Ability::Static(StaticAbility::Prevent {
                        then: None,
                        combat: None,
                        to: None,
                        from: Some(ObjectFilter::permanent().among(Objects::named("remembered"))),
                        to_player: None,
                        amount: Default::default(),
                    }),
                ]))),
            ]),
        )
        .with_text("+1: Until your next turn, prevent all damage that would be dealt to and dealt by target permanent an opponent controls."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::this_turn_only(StaticAbility::AdditionalLand),
            ]),
        )
        .with_text("−1: Draw a card. You may play an additional land this turn."),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![
                    Ability::triggered(
                        Trigger::your_end_step(),
                        vec![],
                        Effect::create_tokens(token("bng", token_ids::KRAKEN_9_9_BLUE), 1),
                    )
                    .with_text("At the beginning of your end step, create a 9/9 blue Kraken creature token."),
                ],
            },
        )
        .with_text("−5: You get an emblem with \"At the beginning of your end step, create a 9/9 blue Kraken creature token.\""),
    )
}
