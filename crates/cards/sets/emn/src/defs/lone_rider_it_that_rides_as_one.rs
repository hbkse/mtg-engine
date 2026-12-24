use crate::ids::LONE_RIDER_IT_THAT_RIDES_AS_ONE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Lone Rider: First strike, lifelink
// At the beginning of the end step, if you gained 3 or more life this turn, transform this creature.
// // It That Rides as One: First strike, trample, lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONE_RIDER_IT_THAT_RIDES_AS_ONE,
        "Lone Rider",
        "{1}{W}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Lifelink])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 3,
            },
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of the end step, if you gained 3 or more life this turn, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            LONE_RIDER_IT_THAT_RIDES_AS_ONE,
            "It That Rides as One",
            "",
            &["Eldrazi", "Horror"],
            4,
            4,
        )
        .with_keywords(&[Keyword::FirstStrike, Keyword::Trample, Keyword::Lifelink]),
    )
}
