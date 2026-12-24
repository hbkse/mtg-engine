use crate::helpers::*;
use crate::ids::LORCAN_WARLOCK_COLLECTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Lorcan, Warlock Collector: Flying
// Whenever a creature card is put into an opponent's graveyard from anywhere, you may pay life equal to its mana value. If you do, put it onto the battlefield under your control. It's a Warlock in addition to its other types.
// If a Warlock you control would die, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORCAN_WARLOCK_COLLECTOR,
        "Lorcan, Warlock Collector",
        "{5}{B}{B}",
        &["Devil"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            // Rule 404.2: a card goes to its owner's graveyard; a token
            // isn't a card.
            Trigger::put_into_graveyard_from(
                ObjectFilter::card_in_graveyard()
                    .owned_by(ControllerFilter::Opponent)
                    .with_type(CardType::Creature)
                    .represented_by_card(),
                FilterZone::Any,
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        // Rule 400.7: the card's in the graveyard, not that
                        // of a copy it was.
                        what: Quantity::CardManaValue,
                    },
                },
                then: Some(Box::new(Effect::seq(vec![
                    // Rule 611.2e: it's a Warlock as it enters.
                    Effect::EntersWith {
                        what: Objects::Triggering,
                        changes: CharacteristicChanges {
                            add_subtypes: strings(&["Warlock"]),
                            ..Default::default()
                        },
                    },
                    Effect::PutOntoBattlefield {
                        what: Objects::Triggering,
                        owner_controls: false,
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature card is put into an opponent's graveyard from anywhere, you may pay life equal to its mana value. If you do, put it onto the battlefield under your control. It's a Warlock in addition to its other types."),
    )
    // Rule 614.1a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::permanent().subtype("Warlock").you_control(),
        },
        instead: Instead::Exile,
    }))
}
