use crate::helpers::*;
use crate::ids::MOOGLES_VALOR;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Moogles' Valor: For each creature you control, create a 1/2 white Moogle creature token with lifelink. Then creatures you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOOGLES_VALOR, "Moogles' Valor", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("fin", token_ids::MOOGLE)),
                count: count(creatures_you_control()),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
            // Rule 611.2c: the creatures you control as it resolves, the
            // new Moogles included.
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Indestructible),
        ]),
    )
}
