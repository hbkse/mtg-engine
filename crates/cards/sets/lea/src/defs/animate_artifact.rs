use crate::ids::ANIMATE_ARTIFACT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Animate Artifact: Enchant artifact
// As long as enchanted artifact isn't a creature, it's an artifact creature with power and toughness each equal to its mana value.
pub fn card() -> CardDefinition {
    // Rules 613.4b / 611.3a: base power and toughness computed for the
    // enchanted artifact; the condition is judged without this effect.
    let mana_value = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ManaValue,
    };
    CardDefinition::enchantment(ANIMATE_ARTIFACT, "Animate Artifact", "{3}{U}")
        .with_subtypes(&["Aura"])
        .with_ability(Ability::Enchant(
            ObjectFilter::permanent().with_type(CardType::Artifact),
        ))
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::permanent().not_type(CardType::Creature),
            },
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached(),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    set_base_pt_amounts: Some((mana_value(), mana_value())),
                    ..Default::default()
                },
            },
        ))
}
