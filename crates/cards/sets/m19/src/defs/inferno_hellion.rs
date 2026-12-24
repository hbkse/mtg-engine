use crate::ids::INFERNO_HELLION;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Inferno Hellion: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// At the beginning of each end step, if this creature attacked or blocked this turn, its owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INFERNO_HELLION,
        "Inferno Hellion",
        "{3}{R}",
        &["Hellion"],
        7,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::Any(vec![
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature().attacked_this_turn(),
                },
                Condition::Happened {
                    event: EventFilter::new(EventKind::Blocks).object(ObjectFilter::attached_self()),
                    window: Window::ThisTurn,
                },
            ]),
            vec![],
            // Rule 701.24a: put into its owner's library, then shuffled.
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text("At the beginning of each end step, if this creature attacked or blocked this turn, its owner shuffles it into their library."),
    )
}
