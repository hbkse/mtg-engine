use crate::helpers::*;
use crate::ids::MARY_READ_AND_ANNE_BONNY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Mary Read and Anne Bonny: Haste
// {T}: Draw a card, then discard a card.
// Whenever you discard an Island, Pirate, or Vehicle card, create a tapped Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARY_READ_AND_ANNE_BONNY, "Mary Read and Anne Bonny", "{1}{U}{R}", &["Human", "Assassin", "Pirate"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], loot())
                .with_text("{T}: Draw a card, then discard a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::discarded(Who::You).object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .subtype("Island")
                            .subtype("Pirate")
                            .subtype("Vehicle"),
                    ),
                ),
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("acr", token_ids::TREASURE)),
                    count: Amount::Fixed(1),
                    tapped: true,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("Whenever you discard an Island, Pirate, or Vehicle card, create a tapped Treasure token."),
        )
}
