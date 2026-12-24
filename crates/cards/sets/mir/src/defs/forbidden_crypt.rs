use crate::helpers::*;
use crate::ids::FORBIDDEN_CRYPT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Forbidden Crypt: If you would draw a card, return a card from your graveyard to your hand instead. If you can't, you lose the game.
// If a card would be put into your graveyard from anywhere, exile that card instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORBIDDEN_CRYPT, "Forbidden Crypt", "{3}{B}{B}")
        // Rules 614.1a / 614.11: a draw replaced by another action.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Effect(Box::new(Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_graveyard().you_own()),
                    n: 1,
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::GraveyardOf(PlayerRef::Controller),
                    filter: ObjectFilter::in_zone(FilterZone::Any),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                // Rule 104.3e: an effect says a player loses.
                Effect::LoseGame {
                    player: PlayerRef::Controller,
                },
            ))),
        }))
        // Rule 614.1a: "exile that card instead" (a card: not a token).
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::PutIntoGraveyard {
                what: ObjectFilter::in_zone(FilterZone::Any)
                    .you_own()
                    .represented_by_card(),
            },
            instead: Instead::Exile,
        }))
}
