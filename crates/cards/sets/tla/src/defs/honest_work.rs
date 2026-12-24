use crate::helpers::*;
use crate::ids::HONEST_WORK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;

// Honest Work: Enchant creature an opponent controls
// When this Aura enters, tap enchanted creature and remove all counters from it.
// Enchanted creature loses all abilities and is a Citizen with base power and toughness 1/1 and "{T}: Add {C}" named Humble Merchant. (It loses all other creature types and names.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(HONEST_WORK, "Honest Work", "{U}", opponents_creature())
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Tap(Objects::Attached),
                Effect::RemoveAllCounters(Objects::Attached),
            ]))
            .with_text(
                "When this Aura enters, tap enchanted creature and remove all counters from it.",
            ),
        )
        .with_ability(becomes(CharacteristicChanges {
            set_subtypes: Some(vec!["Citizen".into()]),
            lose_all_abilities: true,
            add_abilities: vec![Ability::tap_for_mana(Colorless)],
            set_base_pt: Some((1, 1)),
            set_name: Some("Humble Merchant".into()),
            ..Default::default()
        }))
}
