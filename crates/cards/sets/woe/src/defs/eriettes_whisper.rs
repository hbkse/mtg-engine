use crate::helpers::*;
use crate::ids::ERIETTES_WHISPER;
use crate::token_ids::WICKED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Eriette's Whisper: Target opponent discards two cards. Create a Wicked Role token attached to up to one target creature you control. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1. When this token is put into a graveyard, each opponent loses 1 life.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ERIETTES_WHISPER, "Eriette's Whisper", "{3}{B}").spell(
        vec![
            TargetSpec::opponent(),
            TargetSpec::object(ObjectFilter::creature().you_control()).optional(),
        ],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(2)),
            },
            create_role(WICKED, Objects::Target(1)),
        ]),
    )
}
