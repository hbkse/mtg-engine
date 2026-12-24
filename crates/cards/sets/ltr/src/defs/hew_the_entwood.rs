use crate::helpers::*;
use crate::ids::HEW_THE_ENTWOOD;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Hew the Entwood: Sacrifice any number of lands. Reveal the top X cards of your library, where X is the number of lands sacrificed this way. Choose any number of artifact and/or land cards revealed this way. Put all nonland cards chosen this way onto the battlefield, then put all land cards chosen this way onto the battlefield tapped, then put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let x = || Amount::named("sacrificed");
    let revealed = || ObjectFilter::card_in_library().among(Objects::named("revealed"));
    let chosen = || ObjectFilter::card_in_library().among(Objects::named("chosen"));
    let enter = |what: ObjectFilter, tapped: bool| Effect::PutOntoBattlefield {
        what: Objects::Matching(what),
        owner_controls: false,
        under: None,
        attached_to: None,
        tapped,
        counters: vec![],
    };
    CardDefinition::sorcery(HEW_THE_ENTWOOD, "Hew the Entwood", "{3}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 107.1c: "any number" may be none.
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )
            .named("lands"),
            Effect::sacrifice(Objects::named("lands")).named("sacrificed"),
            Effect::reveal_top(x()).named("revealed"),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(x()),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Artifact, CardType::Land]),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("chosen"),
            // An artifact land is a land card: it enters with the lands.
            enter(chosen().not_type(CardType::Land), false),
            enter(chosen().with_type(CardType::Land), true),
            Effect::PutIntoLibrary {
                what: Objects::Matching(revealed()),
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]),
    )
}
