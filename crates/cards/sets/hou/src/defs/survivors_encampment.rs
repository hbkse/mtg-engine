use crate::helpers::*;
use crate::ids::SURVIVORS_ENCAMPMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Survivors' Encampment: {T}: Add {C}.
// {T}, Tap an untapped creature you control: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(SURVIVORS_ENCAMPMENT, "Survivors' Encampment")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::tap_matching(creatures_you_control(), 1)],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
