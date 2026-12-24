use crate::ids::DOOMSDAY_EXCRUCIATOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Doomsday Excruciator: Flying
// When this creature enters, if it was cast, each player exiles all but the bottom six cards of their library face down.
// At the beginning of your upkeep, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMSDAY_EXCRUCIATOR,
        "Doomsday Excruciator",
        "{B}{B}{B}{B}{B}{B}",
        &["Demon"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::WasCast,
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ExileFaceDown(Objects::TopOfLibrary {
                    of: PlayerRef::ThatPlayer,
                    count: Box::new(Amount::Plus(
                        Box::new(Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::card_in_library().controlled_by_that_player(),
                            ),
                            what: Aggregate::Count,
                        }),
                        -6,
                    )),
                })),
            },
        )
        .with_text("When this creature enters, if it was cast, each player exiles all but the bottom six cards of their library face down."),
    )
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::draw(1))
            .with_text("At the beginning of your upkeep, draw a card."),
    )
}
