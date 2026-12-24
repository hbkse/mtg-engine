use crate::helpers::*;
use crate::ids::EXCAVATION_TECHNIQUE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Excavation Technique: Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it. Players may choose new targets for their copies.)
// Destroy target nonland permanent. Its controller creates two Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXCAVATION_TECHNIQUE, "Excavation Technique", "{3}{W}")
        .with_ability(Ability::demonstrate())
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::CreateTokens {
                    player: PlayerRef::ControllerOfTarget(0),
                    token: Box::new(token("fdn", token_ids::TREASURE)),
                    count: Amount::Fixed(2),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ]),
        )
}
