use crate::ids::OPERATIONS_OFFICER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Operations Officer: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// When this creature enters, draw a card.
// Whenever this creature attacks, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OPERATIONS_OFFICER,
        "Operations Officer",
        "{3}{W}",
        &["Human", "Officer"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever this creature attacks, put a +1/+1 counter on it."),
    )
}
