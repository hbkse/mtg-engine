use crate::ids::TIMELESS_LOTUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Timeless Lotus: Timeless Lotus enters tapped.
// {T}: Add {W}{U}{B}{R}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TIMELESS_LOTUS, "Timeless Lotus", "{5}")
        .legendary()
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![White, Blue, Black, Red, Green])),
        ))
}
