use crate::helpers::*;
use crate::ids::SERRAS_SANCTUM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Serra's Sanctum: {T}: Add {W} for each enchantment you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(SERRAS_SANCTUM, "Serra's Sanctum")
        .legendary()
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Per {
                mana: ManaType::White,
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            }),
        ))
}
