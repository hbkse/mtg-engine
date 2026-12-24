use crate::helpers::*;
use crate::ids::CONSPIRACY_THEORIST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, ResolutionCost,
};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Conspiracy Theorist: Whenever this creature attacks, you may pay {1} and discard a card. If you do, draw a card.
// Whenever you discard one or more nonland cards, you may exile one of them from your graveyard. If you do, you may cast it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSPIRACY_THEORIST,
        "Conspiracy Theorist",
        "{1}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 118.12: both parts together, or neither.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::All(vec![
                    ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    ResolutionCost::Discard { count: 1 },
                ]),
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {1} and discard a card. If you do, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the cards discarded together; they are
            // `Objects::named("them")` ("one of them").
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Discarded)
                    .by(Who::You)
                    .object(ObjectFilter::card_in_graveyard().not_type(CardType::Land)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard()
                        .not_type(CardType::Land)
                        .among(Objects::named("them")),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::exile(Objects::named("chosen")).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("Whenever you discard one or more nonland cards, you may exile one of them from your graveyard. If you do, you may cast it this turn."),
    )
}
