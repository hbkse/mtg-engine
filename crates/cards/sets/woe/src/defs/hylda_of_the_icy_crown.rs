use crate::helpers::*;
use crate::ids::HYLDA_OF_THE_ICY_CROWN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Hylda of the Icy Crown: Whenever you tap an untapped creature an opponent controls, you may pay {1}. When you do, choose one —
// • Create a 4/4 white and blue Elemental creature token.
// • Put a +1/+1 counter on each creature you control.
// • Scry 2, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYLDA_OF_THE_ICY_CROWN,
        "Hylda of the Icy Crown",
        "{2}{W}{U}",
        &["Human", "Warlock"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        // Rule 701.26a: "you tap" is the player who tapped it.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Tapped)
                    .object(ObjectFilter::creature().opponent_controls())
                    .with(EventPredicate::CauseControlledBy(Who::You)),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rule 603.12: a modal reflexive trigger.
                then: Some(Box::new(Effect::reflexive_modal(
                    vec![
                        (
                            vec![],
                            Effect::create_tokens(
                                token("woe", token_ids::ELEMENTAL_4_4_WHITE_BLUE),
                                1,
                            ),
                        ),
                        (
                            vec![],
                            plus_one_counter_on(Objects::Matching(creatures_you_control())),
                        ),
                        (vec![], Effect::seq(vec![Effect::scry(2), Effect::draw(1)])),
                    ],
                    Amount::Fixed(1),
                    false,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever you tap an untapped creature an opponent controls, you may pay {1}. When you do, choose one —\n• Create a 4/4 white and blue Elemental creature token.\n• Put a +1/+1 counter on each creature you control.\n• Scry 2, then draw a card."),
    )
}
