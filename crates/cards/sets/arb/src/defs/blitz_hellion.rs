use crate::ids::BLITZ_HELLION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Blitz Hellion: Trample, haste
// At the beginning of the end step, this creature's owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLITZ_HELLION, "Blitz Hellion", "{3}{R}{G}", &["Hellion"], 7, 7)
        .with_keywords(&[Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::Any),
                vec![],
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("At the beginning of the end step, this creature's owner shuffles it into their library."),
        )
}
