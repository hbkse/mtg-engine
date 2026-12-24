use crate::helpers::*;
use crate::ids::SUNKEN_RUINS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Sunken Ruins: {T}: Add {C}.
// {U/B}, {T}: Add {U}{U}, {U}{B}, or {B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SUNKEN_RUINS, "Sunken Ruins")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{U/B}"), Cost::Tap],
            Effect::produce(ManaProduce::AnyCombination {
                count: Amount::Fixed(2),
                options: vec![ManaType::Blue, ManaType::Black],
                colors_of: None,
            }),
        ))
}
