use crate::helpers::*;
use crate::ids::CHANDRAS_REGULATOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Chandra's Regulator: Whenever you activate a loyalty ability of a Chandra planeswalker, you may pay {1}. If you do, copy that ability. You may choose new targets for the copy.
// {1}, {T}, Discard a Mountain card or a red card: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CHANDRAS_REGULATOR, "Chandra's Regulator", "{1}{R}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::LoyaltyAbility)
                        .with(EventPredicate::Source(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Planeswalker)
                                .subtype("Chandra"),
                        )),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::CopyAbility { target: Objects::TriggeringOther })),
                    otherwise: None,
                },
            )
            .with_text("Whenever you activate a loyalty ability of a Chandra planeswalker, you may pay {1}. If you do, copy that ability. You may choose new targets for the copy."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Mana(cost("{1}")),
                    Cost::Tap,
                    Cost::DiscardMatching(ObjectFilter::card_in_hand().any_of(vec![
                        ObjectFilter::card_in_hand().subtype("Mountain"),
                        ObjectFilter::card_in_hand().color(Color::Red),
                    ])),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Discard a Mountain card or a red card: Draw a card."),
        )
}
