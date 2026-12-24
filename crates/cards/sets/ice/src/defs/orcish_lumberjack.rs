use crate::helpers::*;
use crate::ids::ORCISH_LUMBERJACK;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Orcish Lumberjack: {T}, Sacrifice a Forest: Add three mana in any combination of {R} and/or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCISH_LUMBERJACK,
        "Orcish Lumberjack",
        "{R}",
        &["Orc"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Forest").you_control()),
        ],
        Effect::produce(ManaProduce::any_combination_of(
            Amount::Fixed(3),
            vec![ManaType::Red, ManaType::Green],
        )),
    ))
}
