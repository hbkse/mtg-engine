use crate::ids::GREY_HAVENS_NAVIGATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Grey Havens Navigator: Flash
// When this creature enters, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREY_HAVENS_NAVIGATOR,
        "Grey Havens Navigator",
        "{2}{U}",
        &["Elf", "Pilot"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(1))
            .with_text("When this creature enters, scry 1."),
    )
}
