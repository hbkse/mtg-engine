use crate::helpers::*;
use crate::ids::INDULGING_PATRICIAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::turn::Step;

// Indulging Patrician: Flying
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// At the beginning of your end step, if you gained 3 or more life this turn, each opponent loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDULGING_PATRICIAN,
        "Indulging Patrician",
        "{1}{W}{B}",
        &["Vampire", "Noble"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 3,
            },
            vec![],
            lose(3, PlayerRef::EachOpponent),
        )
        .with_text("At the beginning of your end step, if you gained 3 or more life this turn, each opponent loses 3 life."),
    )
}
