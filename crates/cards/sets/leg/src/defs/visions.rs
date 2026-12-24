use crate::ids::VISIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Visions: Look at the top five cards of target player's library. You may then have that player shuffle that library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VISIONS, "Visions", "{W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // Rule 701.20e: shown only to you; the cards stay where they are.
            Effect::LookAt {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(5)),
                },
                player: PlayerRef::Controller,
            },
            // Rule 701.24a.
            Effect::Optional {
                effect: Box::new(Effect::Shuffle {
                    player: PlayerRef::Target(0),
                }),
            },
        ]),
    )
}
