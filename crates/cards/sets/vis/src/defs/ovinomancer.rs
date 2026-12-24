use crate::helpers::*;
use crate::ids::OVINOMANCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ovinomancer: When this creature enters, sacrifice it unless you return three basic lands you control to their owner's hand.
// {T}, Return this creature to its owner's hand: Destroy target creature. It can't be regenerated. That creature's controller creates a 0/1 green Sheep creature token.
pub fn card() -> CardDefinition {
    let basics = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .supertype(Supertype::Basic)
            .you_control()
    };
    // No exact Scryfall counterpart (the existing Sheep is a 1/1 white one).
    let sheep = CardDefinition::creature_token("Sheep", &[Color::Green], &["Sheep"], 0, 1);
    CardDefinition::creature(
        OVINOMANCER,
        "Ovinomancer",
        "{2}{U}",
        &["Human", "Wizard"],
        0,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Perform {
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::ThatPlayer, basics(), 3).named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ])),
                payable: Some(Condition::AmountAtLeast {
                    amount: count(basics()),
                    n: 3,
                }),
            },
            then: None,
            otherwise: Some(Box::new(Effect::sacrifice(Objects::Matching(
                ObjectFilter::attached_self(),
            )))),
        })
        .with_text("When this creature enters, sacrifice it unless you return three basic lands you control to their owner's hand."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::ReturnThisToHand],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::destroy_no_regeneration(Objects::Target(0)),
                Effect::create_tokens_for(
                    PlayerRef::ControllerOfTarget(0),
                    sheep,
                    Amount::Fixed(1),
                ),
            ]),
        )
        .with_text("{T}, Return this creature to its owner's hand: Destroy target creature. It can't be regenerated. That creature's controller creates a 0/1 green Sheep creature token."),
    )
}
