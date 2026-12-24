use crate::helpers::*;
use crate::ids::STROKE_OF_MIDNIGHT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Stroke of Midnight: Destroy target nonland permanent. Its controller creates a 1/1 white Human creature token.
// (Its controller, by last known information once it's destroyed,
// creates the token whether or not it was destroyed.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STROKE_OF_MIDNIGHT, "Stroke of Midnight", "{2}{W}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::CreateTokens {
                player: PlayerRef::ControllerOfTarget(0),
                token: Box::new(token("fdn", token_ids::HUMAN_1_1_WHITE)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
