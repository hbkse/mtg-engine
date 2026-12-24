use crate::ids::BASIC_CONJURATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Basic Conjuration: Look at the top six cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BASIC_CONJURATION, "Basic Conjuration", "{1}{G}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
                Effect::gain_life(3),
            ]),
        )
}
