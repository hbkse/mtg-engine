use crate::ids::LORD_OF_CHANGE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lord of Change: Flying, ward {3}
// Architect of Deception — When this creature enters, draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LORD_OF_CHANGE, "Lord of Change", "{6}{U}", &["Demon"], 6, 6)
        .with_keywords(&[Flying])
        .with_ability(Ability::ward("{3}", 0))
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(3))
                .with_text("Architect of Deception — When this creature enters, draw three cards."),
        )
}
