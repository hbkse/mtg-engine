use crate::helpers::*;
use crate::ids::KAZANDU_BLADEMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kazandu Blademaster: First strike, vigilance
// Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAZANDU_BLADEMASTER,
        "Kazandu Blademaster",
        "{W}{W}",
        &["Human", "Soldier", "Ally"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::plus_one_counters_on_self(1)),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature."),
    )
}
