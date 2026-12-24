use crate::ids::WAY_OF_THE_MIND_SCULPTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};

// Way of the Mind Sculptor: When Way of the Mind Sculptor enters, empower Jace 5. (Put five loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.") Whenever you activate a loyalty ability, if you removed two or more loyalty counters to activate it, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        WAY_OF_THE_MIND_SCULPTOR,
        "Way of the Mind Sculptor",
        "{4}{U}",
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::empower_jace(5))
            .with_text("When Way of the Mind Sculptor enters, empower Jace 5."),
    )
    .with_ability(
        // Rule 603.4: the counters removed are the event's amount.
        Ability::triggered_if(
            Trigger::activates_ability(Who::You, true),
            Condition::AmountAtLeast {
                amount: Amount::EventAmount,
                n: 2,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you activate a loyalty ability, if you removed two or more loyalty counters to activate it, draw a card."),
    )
}
