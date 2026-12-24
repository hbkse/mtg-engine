use crate::helpers::*;
use crate::ids::EMERGENCY_EJECT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Emergency Eject: Destroy target nonland permanent. Its controller creates a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(EMERGENCY_EJECT, "Emergency Eject", "{2}{W}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::CreateTokens {
                player: PlayerRef::ControllerOfTarget(0),
                token: Box::new(token("eoe", token_ids::LANDER)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
