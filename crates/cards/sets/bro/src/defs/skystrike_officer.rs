use crate::helpers::*;
use crate::ids::SKYSTRIKE_OFFICER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Skystrike Officer: Flying
// Whenever this creature attacks, create a 1/1 colorless Soldier artifact creature token.
// Tap three untapped Soldiers you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYSTRIKE_OFFICER, "Skystrike Officer", "{2}{U}", &["Human", "Soldier"], 2, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::create_tokens(token("bro", token_ids::SOLDIER_1_1_COLORLESS), 1),
            )
            .with_text("Whenever this creature attacks, create a 1/1 colorless Soldier artifact creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(ObjectFilter::permanent()
                        .you_control()
                        .subtype("Soldier")
                        .tapped(false), 3)],
                vec![],
                Effect::draw(1),
            )
            .with_text("Tap three untapped Soldiers you control: Draw a card."),
        )
}
