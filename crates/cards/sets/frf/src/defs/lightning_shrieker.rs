use crate::ids::LIGHTNING_SHRIEKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Lightning Shrieker: Flying, trample, haste
// At the beginning of the end step, this creature's owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIGHTNING_SHRIEKER, "Lightning Shrieker", "{4}{R}", &["Dragon"], 5, 5)
    .with_keywords(&[Keyword::Flying, Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::PutIntoLibrary { what: Objects::This, position: LibraryPosition::Shuffled },
        )
        .with_text("At the beginning of the end step, this creature's owner shuffles it into their library."),
    )
}
