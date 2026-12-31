use crate::ids::SPARK_RUPTURE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Spark Rupture: When this enchantment enters, draw a card.
// Each planeswalker with one or more loyalty counters on it loses all abilities and is a creature with power and toughness each equal to the number of loyalty counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPARK_RUPTURE, "Spark Rupture", "{2}{W}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this enchantment enters, draw a card."),
        )
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(mtg_engine_core::card::CardType::Planeswalker)
                .with_counter(CounterKind::Loyalty),
            changes: mtg_engine_core::effect::CharacteristicChanges {
                lose_all_abilities: true,
                // Rule 205.1a: creatures, no longer planeswalkers.
                set_types: Some(vec![mtg_engine_core::card::CardType::Creature]),
                base_pt_from_counters: Some(CounterKind::Loyalty),
                ..Default::default()
            },
        }))
}
