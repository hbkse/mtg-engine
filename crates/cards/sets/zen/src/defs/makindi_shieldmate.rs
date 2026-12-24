use crate::helpers::*;
use crate::ids::MAKINDI_SHIELDMATE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Makindi Shieldmate: Defender
// Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAKINDI_SHIELDMATE,
        "Makindi Shieldmate",
        "{2}{W}",
        &["Kor", "Soldier", "Ally"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender])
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
