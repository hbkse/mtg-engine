use crate::ids::CONFOUNDING_CONUNDRUM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Confounding Conundrum: When this enchantment enters, draw a card.
// Whenever a land an opponent controls enters, if that player had another land enter the battlefield under their control this turn, they return a land they control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONFOUNDING_CONUNDRUM, "Confounding Conundrum", "{1}{U}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this enchantment enters, draw a card."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .opponent_controls(),
                ),
                Condition::AmountAtLeast {
                    amount: Amount::count_this_turn(
                        EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Land))
                            .with(EventPredicate::ControlledThen(Who::Opponent)),
                    ),
                    n: 2,
                },
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOf(That::Triggering),
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .controlled_by_that_player(),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }.named("chosen"),
                        Effect::ReturnToHand(Objects::named("chosen")),
                    ])),
                },
            )
            .with_text("Whenever a land an opponent controls enters, if that player had another land enter the battlefield under their control this turn, they return a land they control to its owner's hand."),
        )
}
