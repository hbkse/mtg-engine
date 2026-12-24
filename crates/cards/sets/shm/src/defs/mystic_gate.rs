use crate::helpers::*;
use crate::ids::MYSTIC_GATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Mystic Gate: {T}: Add {C}.
// {W/U}, {T}: Add {W}{W}, {W}{U}, or {U}{U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(MYSTIC_GATE, "Mystic Gate")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{W/U}"), Cost::Tap],
            Effect::produce(ManaProduce::AnyCombination {
                count: Amount::Fixed(2),
                options: vec![ManaType::White, ManaType::Blue],
                colors_of: None,
            }),
        ))
}
