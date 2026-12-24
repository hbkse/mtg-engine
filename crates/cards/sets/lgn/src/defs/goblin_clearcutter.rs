use crate::helpers::*;
use crate::ids::GOBLIN_CLEARCUTTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Goblin Clearcutter: {T}, Sacrifice a Forest: Add three mana in any combination of {R} and/or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_CLEARCUTTER,
        "Goblin Clearcutter",
        "{3}{R}",
        &["Goblin"],
        3,
        3,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap, sacrifice_a("Forest")],
        Effect::produce(ManaProduce::any_combination_of(
            Amount::Fixed(3),
            vec![ManaType::Red, ManaType::Green],
        )),
    ))
}
