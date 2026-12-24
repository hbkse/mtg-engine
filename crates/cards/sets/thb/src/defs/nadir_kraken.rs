use crate::helpers::*;
use crate::ids::NADIR_KRAKEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Nadir Kraken: Whenever you draw a card, you may pay {1}. If you do, put a +1/+1 counter on this creature and create a 1/1 blue Tentacle creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NADIR_KRAKEN,
        "Nadir Kraken",
        "{1}{U}{U}",
        &["Kraken"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, None),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    plus_one(Objects::This, 1),
                    Effect::create_tokens(token("thb", token_ids::TENTACLE), 1),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever you draw a card, you may pay {1}. If you do, put a +1/+1 counter on this creature and create a 1/1 blue Tentacle creature token."),
    )
}
