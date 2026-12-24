use crate::ids::VIRTUAL_ASSISTANT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Virtual Assistant: Defender
// Whenever you cast a spell using teamwork, create a 1/1 colorless Robot Hero artifact creature token with flying.
pub fn card() -> CardDefinition {
    // Scryfall has no card for this token (the Robot Hero token is 2/1).
    let robot_hero = CardDefinition::creature_token("Robot Hero", &[], &["Robot", "Hero"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying]);
    CardDefinition::creature(VIRTUAL_ASSISTANT, "Virtual Assistant", "{1}{U}", &["Illusion", "Advisor"], 3, 3)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Defender])
.with_ability(Ability::triggered(
    Trigger::you_cast(ObjectFilter::spell().cast_using_teamwork()),
    vec![],
    Effect::create_tokens(robot_hero, 1),
).with_text("Whenever you cast a spell using teamwork, create a 1/1 colorless Robot Hero artifact creature token with flying."))
}
