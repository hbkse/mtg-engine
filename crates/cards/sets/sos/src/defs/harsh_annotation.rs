use crate::helpers::*;
use crate::ids::HARSH_ANNOTATION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Harsh Annotation: Destroy target creature. Its controller creates a 1/1 white and black Inkling creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HARSH_ANNOTATION, "Harsh Annotation", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::CreateTokens {
                player: PlayerRef::ControllerOfTarget(0),
                token: Box::new(token("sos", token_ids::INKLING_1_1_WHITE_BLACK)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
