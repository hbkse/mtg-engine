use crate::ids::TOWER_GEIST;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Tower Geist: Flying
// When this creature enters, look at the top two cards of your library. Put one of them into your hand and the other into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOWER_GEIST, "Tower Geist", "{3}{U}", &["Spirit"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(2),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            )
            .with_text("When this creature enters, look at the top two cards of your library. Put one of them into your hand and the other into your graveyard."),
        )
}
