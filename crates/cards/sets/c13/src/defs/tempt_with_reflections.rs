use crate::helpers::*;
use crate::ids::TEMPT_WITH_REFLECTIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Tempt with Reflections: Tempting offer — Choose target creature you control. Create a token that's a copy of that creature. Each opponent may create a token that's a copy of that creature. For each opponent who does, create a token that's a copy of that creature.
pub fn card() -> CardDefinition {
    let copy = |player: PlayerRef| Effect::CreateTokenCopies {
        of: Objects::Target(0),
        count: Amount::Fixed(1),
        extra: vec![],
        extra_subtypes: vec![],
        player: Some(player),
        except: Default::default(),
        tapped: false,
        attached_to: None,
    };
    CardDefinition::sorcery(TEMPT_WITH_REFLECTIONS, "Tempt with Reflections", "{3}{U}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            copy(PlayerRef::Controller),
            // Two players: the one opponent who may, then you if they do.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        copy(PlayerRef::ThatPlayer),
                        copy(PlayerRef::Controller),
                    ])),
                }),
            },
        ]),
    )
}
