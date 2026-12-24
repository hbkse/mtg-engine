use crate::ids::BLOSSOMING_TORTOISE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Blossoming Tortoise: Whenever this creature enters or attacks, mill three cards, then return a land card from your graveyard to the battlefield tapped.
// Activated abilities of lands you control cost {1} less to activate.
// Land creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOSSOMING_TORTOISE,
        "Blossoming Tortoise",
        "{2}{G}{G}",
        &["Turtle"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Land),
                    min: 1,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever this creature enters or attacks, mill three cards, then return a land card from your graveyard to the battlefield tapped."),
    )
    // Rule 602.2b: a reduction of the generic mana in the cost.
    .with_ability(Ability::Static(StaticAbility::activation_cost_reduction(
        ObjectFilter::permanent().with_type(CardType::Land).you_control(),
        Amount::Fixed(1),
    )))
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .with(Predicate::Type(vec![CardType::Creature]))
            .you_control(),
        1,
        1,
    ))
}
