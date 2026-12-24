use crate::ids::ERRATIC_MUTATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, LibraryPosition, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Erratic Mutation: Choose target creature. Reveal cards from the top of your library until you reveal a nonland card. That creature gets +X/-X until end of turn, where X is that card's mana value. Put all cards revealed this way on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::named("revealed"),
        what: Quantity::ManaValue,
    };
    CardDefinition::instant(ERRATIC_MUTATION, "Erratic Mutation", "{2}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                count: None,
                choose: None,
            }
            .named("revealed"),
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: Amount::Scaled(Box::new(x()), -1),
            },
            Effect::PutIntoLibrary {
                what: Objects::named("all revealed"),
                position: LibraryPosition::BottomInAnyOrder,
            },
        ]),
    )
}
