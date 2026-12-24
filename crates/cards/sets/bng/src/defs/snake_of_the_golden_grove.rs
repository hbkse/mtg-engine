use crate::ids::SNAKE_OF_THE_GOLDEN_GROVE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Snake of the Golden Grove: Tribute 3 (As this creature enters, an opponent of your choice may put three +1/+1 counters on it.)
// When this creature enters, if tribute wasn't paid, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SNAKE_OF_THE_GOLDEN_GROVE,
        "Snake of the Golden Grove",
        "{4}{G}",
        &["Snake"],
        4,
        4,
    )
    .with_ability(Ability::tribute(3))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::tribute_not_paid(),
            vec![],
            Effect::gain_life(4),
        )
        .with_text("When this creature enters, if tribute wasn't paid, you gain 4 life."),
    )
}
