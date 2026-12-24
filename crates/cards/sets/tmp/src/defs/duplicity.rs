use crate::helpers::*;
use crate::ids::DUPLICITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Duplicity: When this enchantment enters, exile the top five cards of your library face down.
// At the beginning of your upkeep, you may exile all cards from your hand face down. If you do, put all other cards you own exiled with this enchantment into your hand.
// At the beginning of your end step, discard a card.
// When you lose control of this enchantment, put all cards exiled with this enchantment into their owner's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DUPLICITY, "Duplicity", "{3}{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                }),
            )
            .with_text("When this enchantment enters, exile the top five cards of your library face down."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::call(
                            "others",
                            Objects::Matching(
                                ObjectFilter::card_in_exile().exiled_with_source().you_own(),
                            ),
                        ),
                        Effect::ExileFaceDownWithSource(Objects::Matching(
                            ObjectFilter::card_in_hand().you_control(),
                        )),
                        Effect::ReturnToHand(Objects::named("others")),
                    ])),
                },
            )
            .with_text("At the beginning of your upkeep, you may exile all cards from your hand face down. If you do, put all other cards you own exiled with this enchantment into your hand."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::Fixed(1)),
                },
            )
            .with_text("At the beginning of your end step, discard a card."),
        )
        // Rule 603.10d: a control change, or leaving the battlefield.
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::On(
                        EventFilter::gains_control(Who::Any, Who::You)
                            .object(ObjectFilter::attached_self()),
                    ),
                    Trigger::this_leaves(),
                ]),
                vec![],
                Effect::PutIntoGraveyard(Objects::ExiledWithThis),
            )
            .with_text("When you lose control of this enchantment, put all cards exiled with this enchantment into their owner's graveyard."),
        )
}
