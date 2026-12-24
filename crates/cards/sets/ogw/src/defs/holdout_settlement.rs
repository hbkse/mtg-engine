use crate::helpers::*;
use crate::ids::HOLDOUT_SETTLEMENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Holdout Settlement: {T}: Add {C}.
// {T}, Tap an untapped creature you control: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::land(HOLDOUT_SETTLEMENT, "Holdout Settlement")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::mana_ability(
            vec![
                Cost::Tap,
                Cost::tap_matching(ObjectFilter::creature().you_control().tapped(false), 1),
            ],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
