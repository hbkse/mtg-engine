use crate::helpers::*;
use crate::ids::TEMPORAL_CONQUEROR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Temporal Conqueror: When this creature enters, mill three cards. Then return a land card from your graveyard to your hand. If you can't, create a Treasure token. (To mill three cards, put the top three cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPORAL_CONQUEROR,
        "Temporal Conqueror",
        "{2}{G}",
        &["Na'kuhl", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
            // Mandatory when there is one (not "up to").
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: ObjectFilter::card_in_graveyard()
                    .you_control()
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
                Effect::create_tokens(token("trk", token_ids::TREASURE), 1),
            ),
        ]))
        .with_text("When this creature enters, mill three cards. Then return a land card from your graveyard to your hand. If you can't, create a Treasure token."),
    )
}
