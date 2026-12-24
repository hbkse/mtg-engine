use crate::ids::SEARCH_FOR_DAGGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Search for Dagger: Whenever your commander enters or attacks, look at the top six cards of your library. You may reveal a legendary creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    // Rule 903.3: "your commander" is the commander of your deck, whoever
    // controls it; outside a Commander game there is none.
    let your_commander = || {
        ObjectFilter::permanent()
            .commander()
            .owned_by(ControllerFilter::You)
    };
    CardDefinition::enchantment(SEARCH_FOR_DAGGER, "Search for Dagger", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::enters(your_commander()),
                Trigger::attacks(your_commander()),
            ]),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .supertype(Supertype::Legendary),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("Whenever your commander enters or attacks, look at the top six cards of your library. You may reveal a legendary creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
