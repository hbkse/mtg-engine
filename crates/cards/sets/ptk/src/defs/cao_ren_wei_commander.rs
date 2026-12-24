use crate::helpers::*;
use crate::ids::CAO_REN_WEI_COMMANDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Cao Ren, Wei Commander: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// When Cao Ren enters, you lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAO_REN_WEI_COMMANDER,
        "Cao Ren, Wei Commander",
        "{2}{B}{B}",
        &["Human", "Soldier", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Horsemanship])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            lose(3, PlayerRef::Controller),
        )
        .with_text("When Cao Ren enters, you lose 3 life."),
    )
}
