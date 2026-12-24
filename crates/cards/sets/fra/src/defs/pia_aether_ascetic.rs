use crate::ids::PIA_AETHER_ASCETIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Pia, Aether Ascetic: When Pia enters, you may discard a card. If you do, search your library for an enchantment card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIA_AETHER_ASCETIC,
        "Pia, Aether Ascetic",
        "{2}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::search_library(ObjectFilter::card_in_library().with_type(CardType::Enchantment), 1, CardDestination::Hand))),
            otherwise: None,
        })
        .with_text("When Pia enters, you may discard a card. If you do, search your library for an enchantment card, reveal it, put it into your hand, then shuffle."),
    )
}
