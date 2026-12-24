use crate::helpers::*;
use crate::ids::BOROS_STRIKE_CAPTAIN;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Boros Strike-Captain: Battalion — Whenever this creature and at least two other creatures attack, exile the top card of your library. During any turn you attacked with three or more creatures, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOROS_STRIKE_CAPTAIN, "Boros Strike-Captain", "{1}{R/W}{R/W}", &["Minotaur", "Soldier"], 3, 3)
        .with_ability(
            Ability::triggered(
                battalion(),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            // Rule 508.1: each creature you attacked with
                            // this turn, once, in any of its combats.
                            condition: Some(Condition::AmountAtLeast {
                                amount: Amount::count_this_turn(
                                    EventFilter::attacked(Who::You).object(ObjectFilter::creature()),
                                ),
                                n: 3,
                            }),
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("Battalion — Whenever this creature and at least two other creatures attack, exile the top card of your library. During any turn you attacked with three or more creatures, you may play that card."),
        )
}
