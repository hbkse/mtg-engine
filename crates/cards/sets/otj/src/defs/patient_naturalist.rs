use crate::helpers::*;
use crate::ids::PATIENT_NATURALIST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Patient Naturalist: When this creature enters, mill three cards. Put a land card from among the milled cards into your hand. If you can't, create a Treasure token. (To mill three cards, put the top three cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATIENT_NATURALIST,
        "Patient Naturalist",
        "{2}{G}",
        &["Human", "Scout"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            }.named("milled"),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Those(Objects::named("milled")),
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            }.named("taken"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("taken"),
                    n: 0,
                },
                Effect::create_tokens(token("otj", token_ids::TREASURE), 1),
            ),
        ]))
        .with_text("When this creature enters, mill three cards. Put a land card from among the milled cards into your hand. If you can't, create a Treasure token."),
    )
}
