use crate::ids::HOLY_COW;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Holy Cow: Flash
// Flying
// When this creature enters, you gain 2 life and scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(HOLY_COW, "Holy Cow", "{2}{W}", &["Ox", "Angel"], 2, 2)
        .with_keywords(&[Flash, Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![Effect::gain_life(2), Effect::scry(1)]),
            )
            .with_text("When this creature enters, you gain 2 life and scry 1."),
        )
}
