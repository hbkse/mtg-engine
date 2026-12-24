use crate::helpers::*;
use crate::ids::ZUKOS_EXILE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zuko's Exile: Exile target artifact, creature, or enchantment. Its controller creates a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(ZUKOS_EXILE, "Zuko's Exile", "{5}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                Artifact,
                Creature,
                Enchantment,
            ]))],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // Its controller as it last existed on the battlefield.
                Effect::CreateTokens {
                    player: PlayerRef::ControllerOfTarget(0),
                    token: Box::new(token("tla", token_ids::CLUE)),
                    count: Amount::Fixed(1),
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            ]),
        )
}
