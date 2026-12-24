use crate::ids::BOUNTY_OF_SKEMFAR;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Bounty of Skemfar: Reveal the top six cards of your library. You may put up to one land card from among them onto the battlefield tapped and up to one Elf card from among them into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    // One choice from among the revealed cards still on the library.
    let up_to_one = |filter: ObjectFilter, destination: CardDestination| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::Matching(
            ObjectFilter::card_in_library().among(Objects::named("revealed")),
        ),
        filter,
        min: 0,
        max: 1,
        destination,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::sorcery(BOUNTY_OF_SKEMFAR, "Bounty of Skemfar", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call(
                "revealed",
                Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(6)),
                },
            ),
            Effect::Reveal(Objects::named("revealed")),
            up_to_one(
                ObjectFilter::card_in_library().with_type(CardType::Land),
                CardDestination::BattlefieldTapped,
            ),
            up_to_one(
                ObjectFilter::card_in_library().subtype("Elf"),
                CardDestination::Hand,
            ),
            Effect::PutIntoLibrary {
                what: Objects::Matching(
                    ObjectFilter::card_in_library().among(Objects::named("revealed")),
                ),
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]),
    )
}
