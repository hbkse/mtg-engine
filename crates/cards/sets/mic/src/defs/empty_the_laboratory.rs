use crate::ids::EMPTY_THE_LABORATORY;
use mtg_engine_core::Name;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, LibraryPosition, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Empty the Laboratory: Sacrifice X Zombies, then reveal cards from the top of your library until you reveal a number of Zombie creature cards equal to the number of Zombies sacrificed this way. Put those cards onto the battlefield and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EMPTY_THE_LABORATORY, "Empty the Laboratory", "{X}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().subtype("Zombie"),
                count: Amount::X,
            }
            .named("sacrificed"),
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .subtype("Zombie"),
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                count: Some(Amount::named("sacrificed")),
                choose: None,
            }
            .named("found"),
            // They enter together.
            Effect::put_onto_battlefield(Objects::named("found")),
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_library()
                        .among(Objects::Called(Name::ALL_REVEALED))
                        .other_than(Objects::named("found")),
                ),
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]),
    )
}
