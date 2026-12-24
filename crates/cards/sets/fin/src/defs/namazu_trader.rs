use crate::helpers::*;
use crate::ids::NAMAZU_TRADER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Namazu Trader: When this creature enters, you lose 1 life and create a Treasure token.
// Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, surveil 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NAMAZU_TRADER, "Namazu Trader", "{3}{B}", &["Fish", "Citizen"], 3, 4)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                lose(1, PlayerRef::Controller),
                Effect::create_tokens(token("fin", token_ids::TREASURE), 1),
            ]))
            .with_text("When this creature enters, you lose 1 life and create a Treasure token."),
        )
        .with_ability(
            Ability::when_attacks(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: artifact_or_creature().other(),
                },
                then: Some(Box::new(Effect::surveil(2))),
                otherwise: None,
            })
            .with_text("Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, surveil 2."),
        )
}
