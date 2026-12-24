use crate::helpers::*;
use crate::ids::SECURE_THE_SCENE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Secure the Scene: Exile target nonland permanent. Its controller creates a 1/1 white Soldier creature token.
// (Its controller, by last known information once it's exiled.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SECURE_THE_SCENE, "Secure the Scene", "{4}{W}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::CreateTokens {
                player: PlayerRef::ControllerOfTarget(0),
                token: Box::new(token("m21", token_ids::SOLDIER_1_1_WHITE)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        ]),
    )
}
