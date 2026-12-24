use crate::ids::CONSUMING_ABERRATION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Consuming Aberration: Consuming Aberration's power and toughness are each equal to the number of cards in your opponents' graveyards. Whenever you cast a spell, each opponent reveals cards from the top of their library until they reveal a land card, then puts those cards into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSUMING_ABERRATION,
        "Consuming Aberration",
        "{3}{U}{B}",
        &["Horror"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_graveyard().opponent_controls()),
                what: Aggregate::Count,
            },
            toughness: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::card_in_graveyard().opponent_controls()),
                what: Aggregate::Count,
            },
        },
    ))
    .with_ability(Ability::triggered(
        Trigger::you_cast(ObjectFilter::spell()),
        vec![],
        Effect::RevealUntil {
            player: PlayerRef::EachOpponent,
            filter: ObjectFilter::card_in_library().with_type(Land),
            destination: CardDestination::Graveyard,
            rest: RestDestination::Graveyard,
            count: None,
            choose: None,
        },
    ).with_text("Whenever you cast a spell, each opponent reveals cards from the top of their library until they reveal a land card, then puts those cards into their graveyard."))
}
