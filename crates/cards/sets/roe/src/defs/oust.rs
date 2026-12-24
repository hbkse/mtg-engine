use crate::ids::OUST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Oust: Put target creature into its owner's library second from the top. Its controller gains 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OUST, "Oust", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::NthFromTop(2),
            },
            Effect::GainLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Fixed(3),
            },
        ]),
    )
}
