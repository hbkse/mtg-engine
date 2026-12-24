use crate::ids::DISCIPLE_OF_DECEIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;

// Disciple of Deceit: Inspired — Whenever this creature becomes untapped, you may discard a nonland card. If you do, search your library for a card with the same mana value as that card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISCIPLE_OF_DECEIT,
        "Disciple of Deceit",
        "{U}{B}",
        &["Human", "Rogue"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::DiscardMatching {
                    filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::SetX(Amount::Aggregate {
                        over: Objects::named("paid"),
                        what: Aggregate::GreatestManaValue,
                    }),
                    Effect::search_library(
                        ObjectFilter::card_in_library().mana_value_amount(Amount::X),
                        1,
                        CardDestination::Hand,
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Inspired — Whenever this creature becomes untapped, you may discard a nonland card. If you do, search your library for a card with the same mana value as that card, reveal it, put it into your hand, then shuffle."),
    )
}
