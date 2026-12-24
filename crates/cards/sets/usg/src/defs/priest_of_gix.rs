use crate::ids::PRIEST_OF_GIX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Priest of Gix: When this creature enters, add {B}{B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIEST_OF_GIX,
        "Priest of Gix",
        "{2}{B}",
        &["Phyrexian", "Human", "Cleric", "Minion"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Black,
                ManaType::Black,
                ManaType::Black,
            ])),
        )
        .with_text("When this creature enters, add {B}{B}{B}."),
    )
}
