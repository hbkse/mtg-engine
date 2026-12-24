use crate::helpers::*;
use crate::ids::EMRAKULS_EVANGEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Emrakul's Evangel: {T}, Sacrifice this creature and any number of other non-Eldrazi creatures: Create a 3/2 colorless Eldrazi Horror creature token for each creature sacrificed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMRAKULS_EVANGEL,
        "Emrakul's Evangel",
        "{2}{G}",
        &["Human", "Horror"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeThis,
                Cost::sacrifice_any_number(
                    creatures_you_control().other().not_subtype("Eldrazi"),
                    0,
                ),
            ],
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("emn", token_ids::ELDRAZI_HORROR)),
                count: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::Count,
                },
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("{T}, Sacrifice this creature and any number of other non-Eldrazi creatures: Create a 3/2 colorless Eldrazi Horror creature token for each creature sacrificed this way."),
    )
}
