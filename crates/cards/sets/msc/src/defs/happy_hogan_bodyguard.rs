use crate::ids::HAPPY_HOGAN_BODYGUARD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Happy Hogan, Bodyguard: Vigilance
// When Happy Hogan enters, the owner of target creature an opponent controls puts it into their library second from the top or on the bottom.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HAPPY_HOGAN_BODYGUARD, "Happy Hogan, Bodyguard", "{5}{U}", &["Human", "Advisor"], 3, 3)
.legendary()
.with_keywords(&[Keyword::Vigilance])
.with_ability(Ability::triggered(
    Trigger::this_enters(),
    vec![TargetSpec::creature().opponent_controls()],
    Effect::PutIntoLibrary { what: Objects::Target(0), position: LibraryPosition::OwnerChoosesNthFromTopOrBottom(2) },
).with_text("When Happy Hogan enters, the owner of target creature an opponent controls puts it into their library second from the top or on the bottom."))
}
