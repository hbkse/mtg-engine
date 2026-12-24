use crate::ids::GUAN_YU_SAINTED_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Guan Yu, Sainted Warrior: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// When Guan Yu is put into your graveyard from the battlefield, you may shuffle Guan Yu into your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUAN_YU_SAINTED_WARRIOR, "Guan Yu, Sainted Warrior", "{3}{W}{W}", &["Human", "Soldier", "Warrior"], 3, 5).legendary().with_keywords(&[Keyword::Horsemanship]).with_ability(Ability::triggered(Trigger::dies(ObjectFilter::attached_self().you_own()), vec![], Effect::Optional { effect: Box::new(Effect::PutIntoLibrary { what: Objects::Triggering, position: LibraryPosition::Shuffled }) }).with_text("When Guan Yu is put into your graveyard from the battlefield, you may shuffle Guan Yu into your library."))
}
