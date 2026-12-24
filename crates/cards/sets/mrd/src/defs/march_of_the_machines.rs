use crate::ids::MARCH_OF_THE_MACHINES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// March of the Machines: Each noncreature artifact is an artifact creature with power and toughness each equal to its mana value. (Equipment that's a creature can't equip a creature.)
pub fn card() -> CardDefinition {
    // Rules 613.4b / 611.3a: base power and toughness computed for each
    // artifact it affects.
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    CardDefinition::enchantment(MARCH_OF_THE_MACHINES, "March of the Machines", "{3}{U}")
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .not_type(CardType::Creature),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                set_base_pt_amounts: Some((mana_value(), mana_value())),
                ..Default::default()
            },
        }))
}
