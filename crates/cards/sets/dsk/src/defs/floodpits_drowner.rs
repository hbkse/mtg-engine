use crate::helpers::*;
use crate::ids::FLOODPITS_DROWNER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Floodpits Drowner: Flash
// Vigilance
// When this creature enters, tap target creature an opponent controls and put a stun counter on it.
// {1}{U}, {T}: Shuffle this creature and target creature with a stun counter on it into their owners' libraries.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOODPITS_DROWNER,
        "Floodpits Drowner",
        "{1}{U}",
        &["Merfolk"],
        2,
        1,
    )
    .with_keywords(&[Flash, Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().opponent_controls()],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap target creature an opponent controls and put a stun counter on it."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{1}{U}")), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().with_counter(stun()))],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Shuffled,
                },
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Shuffled,
                },
            ]),
        )
        .with_text("{1}{U}, {T}: Shuffle this creature and target creature with a stun counter on it into their owners' libraries."),
    )
}
