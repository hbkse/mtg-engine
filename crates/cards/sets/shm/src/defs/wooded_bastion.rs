use crate::helpers::*;
use crate::ids::WOODED_BASTION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Wooded Bastion: {T}: Add {C}.
// {G/W}, {T}: Add {G}{G}, {G}{W}, or {W}{W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(WOODED_BASTION, "Wooded Bastion")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{G/W}"), Cost::Tap],
            Effect::produce(ManaProduce::AnyCombination {
                count: Amount::Fixed(2),
                options: vec![ManaType::Green, ManaType::White],
                colors_of: None,
            }),
        ))
}
