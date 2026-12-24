use crate::helpers::*;
use crate::ids::MOX_AMBER;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Mox Amber: {T}: Add one mana of any color among legendary creatures and planeswalkers you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOX_AMBER, "Mox Amber", "{0}")
        .legendary()
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::AnyCombination {
                count: Amount::Fixed(1),
                options: all_colors(),
                colors_of: Some(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker])
                        .supertype(Supertype::Legendary)
                        .you_control(),
                ),
            },
        )))
}
