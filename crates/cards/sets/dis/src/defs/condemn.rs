use crate::ids::CONDEMN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Condemn: Put target attacking creature on the bottom of its owner's library. Its controller gains life equal to its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONDEMN, "Condemn", "{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
            Effect::GainLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::Toughness,
                },
            },
        ]),
    )
}
