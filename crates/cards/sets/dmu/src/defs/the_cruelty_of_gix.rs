use crate::helpers::*;
use crate::ids::THE_CRUELTY_OF_GIX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Cruelty of Gix: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
// I — Target opponent reveals their hand. You choose a creature or planeswalker card from it. That player discards that card.
// II — Search your library for a card, put that card into your hand, then shuffle. You lose 3 life.
// III — Put target creature card from a graveyard onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_CRUELTY_OF_GIX, "The Cruelty of Gix", "{3}{B}{B}")
        .with_ability(Ability::read_ahead())
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::opponent()],
                // Rule 701.20a: the hand is revealed; 701.9a: the chosen
                // card is discarded.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("I — Target opponent reveals their hand. You choose a creature or planeswalker card from it. That player discards that card."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
                    lose(3, PlayerRef::Controller),
                ]),
            )
            .with_text("II — Search your library for a card, put that card into your hand, then shuffle. You lose 3 life."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("III — Put target creature card from a graveyard onto the battlefield under your control."),
        )
}
