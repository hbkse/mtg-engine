use crate::ids::DOVIN_HAND_OF_CONTROL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Dovin, Hand of Control: Artifact, instant, and sorcery spells your opponents cast cost {1} more to cast.
// −1: Until your next turn, prevent all damage that would be dealt to and dealt by target permanent an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        DOVIN_HAND_OF_CONTROL,
        "Dovin, Hand of Control",
        "{2}{W/U}",
        "Dovin",
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell()
            .with(Predicate::Controller(ControllerFilter::Opponent))
            .any_type(&[CardType::Artifact, CardType::Instant, CardType::Sorcery]),
        amount: 1,
    }))
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::object(
                ObjectFilter::permanent().opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::call("remembered", Objects::Target(0)),
                Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                    Ability::Static(StaticAbility::Prevent {
                        then: None,
                        combat: None,
                        to: Some(
                            ObjectFilter::permanent().among(Objects::named("remembered")),
                        ),
                        from: None,
                        to_player: None,
                        amount: Default::default(),
                    }),
                    Ability::Static(StaticAbility::Prevent {
                        then: None,
                        combat: None,
                        to: None,
                        from: Some(
                            ObjectFilter::permanent().among(Objects::named("remembered")),
                        ),
                        to_player: None,
                        amount: Default::default(),
                    }),
                ]))),
            ]),
        )
        .with_text("−1: Until your next turn, prevent all damage that would be dealt to and dealt by target permanent an opponent controls."),
    )
}
