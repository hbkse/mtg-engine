use crate::helpers::*;
use crate::ids::ERRAND_RIDER_OF_GONDOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Errand-Rider of Gondor: When this creature enters, draw a card. Then if you don't control a legendary creature, put a card from your hand on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ERRAND_RIDER_OF_GONDOR, "Errand-Rider of Gondor", "{2}{W}", &["Human", "Soldier"], 3, 2).with_ability(
    Ability::when_enters(Effect::seq(vec![
        Effect::draw(1),
        Effect::when(
            Condition::Not(Box::new(you_control_one(
                creatures_you_control().supertype(Supertype::Legendary),
            ))),
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_hand().you_own(),
                    1,
                )
                .named("chosen"),
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::Bottom,
                },
            ]),
        ),
    ]))
    .with_text("When this creature enters, draw a card. Then if you don't control a legendary creature, put a card from your hand on the bottom of your library."),
)
}
