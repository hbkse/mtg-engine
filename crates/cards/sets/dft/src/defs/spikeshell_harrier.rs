use crate::ids::SPIKESHELL_HARRIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spikeshell Harrier: When this creature enters, return target creature or Vehicle an opponent controls to its owner's hand. If that opponent's speed is greater than each other player's speed, reduce that opponent's speed by 1. This effect can't reduce their speed below 1.
pub fn card() -> CardDefinition {
    let speed = |p| Box::new(Amount::Speed(p));
    CardDefinition::creature(
        SPIKESHELL_HARRIER,
        "Spikeshell Harrier",
        "{4}{U}",
        &["Robot", "Turtle"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_of(vec![
                        ObjectFilter::creature(),
                        ObjectFilter::permanent().subtype("Vehicle"),
                    ])
                    .opponent_controls(),
            )],
            // With two players, "that opponent" is the only opponent,
            // and "each other player" is you.
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            speed(PlayerRef::EachOpponent),
                            speed(PlayerRef::Controller),
                        ),
                        n: 1,
                    },
                    Effect::change_speed(PlayerRef::EachOpponent, -1, 1),
                ),
            ]),
        )
        .with_text("When this creature enters, return target creature or Vehicle an opponent controls to its owner's hand. If that opponent's speed is greater than each other player's speed, reduce that opponent's speed by 1. This effect can't reduce their speed below 1."),
    )
}
