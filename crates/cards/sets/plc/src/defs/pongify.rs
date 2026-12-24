use crate::helpers::*;
use crate::ids::PONGIFY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Pongify: Destroy target creature. It can't be regenerated. Its controller creates a 3/3 green Ape creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PONGIFY, "Pongify", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            Effect::CreateTokens {
                player: PlayerRef::ControllerOfTarget(0),
                token: Box::new(token("tsr", token_ids::APE)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
