use crate::helpers::*;
use crate::ids::NATURAL_EMERGENCE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Natural Emergence: When this enchantment enters, return a red or green enchantment you control to its owner's hand.
// Lands you control are 2/2 creatures with first strike. They're still lands.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NATURAL_EMERGENCE, "Natural Emergence", "{2}{R}{G}")
        .with_ability(return_on_enter(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .color(Color::Red)
                .color(Color::Green),
            "When this enchantment enters, return a red or green enchantment you control to its owner's hand.",
        ))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt: Some((2, 2)),
                add_abilities: vec![Ability::Keyword(Keyword::FirstStrike)],
                ..Default::default()
            },
        }))
}
