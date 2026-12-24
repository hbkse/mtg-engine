use crate::helpers::*;
use crate::ids::SILVAN_REVELER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Silvan Reveler: When this creature enters, draw a card, then discard a card. If you discard a land card this way, put it from your graveyard onto the battlefield tapped.
// Landfall — Whenever a land you control enters, you may pay {1}{G}{U}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVAN_REVELER,
        "Silvan Reveler",
        "{2}{G}{U}",
        &["Elf", "Citizen"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            loot().named("discarded"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("discarded"),
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Land),
                },
                Effect::PutOntoBattlefield {
                    what: Objects::named("discarded"),
                    owner_controls: true,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ),
        ]))
        .with_text("When this creature enters, draw a card, then discard a card. If you discard a land card this way, put it from your graveyard onto the battlefield tapped."),
    )
    .with_ability(
        // Rule 113.6: the ability works from the graveyard.
        Ability::triggered_from_graveyard(
            landfall(),
            None,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{G}{U}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may pay {1}{G}{U}. If you do, return this card from your graveyard to your hand."),
    )
}
