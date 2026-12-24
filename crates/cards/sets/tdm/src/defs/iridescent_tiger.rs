use crate::ids::IRIDESCENT_TIGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Iridescent Tiger: When this creature enters, if you cast it, add {W}{U}{B}{R}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRIDESCENT_TIGER,
        "Iridescent Tiger",
        "{4}{R}",
        &["Cat"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![White, Blue, Black, Red, Green])),
        )
        .with_text("When this creature enters, if you cast it, add {W}{U}{B}{R}{G}."),
    )
}
