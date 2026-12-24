use crate::helpers::*;
use crate::ids::BOVINE_INTERVENTION;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bovine Intervention: Destroy target artifact or creature. Its controller creates a 2/2 white Ox creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOVINE_INTERVENTION, "Bovine Intervention", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::CreateTokens {
                player: PlayerRef::ControllerOfTarget(0),
                token: Box::new(token("otj", token_ids::OX_2_2_WHITE)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
