use crate::helpers::*;
use crate::ids::NEELIX_MORAL_SUPPORT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Neelix, Moral Support: When Neelix enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Whenever you gain life, put a +1/+1 counter on Neelix.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEELIX_MORAL_SUPPORT,
        "Neelix, Moral Support",
        "{1}{G}",
        &["Talaxian", "Advisor"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(create_food()).with_text("When Neelix enters, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you gain life, put a +1/+1 counter on Neelix."),
    )
}
