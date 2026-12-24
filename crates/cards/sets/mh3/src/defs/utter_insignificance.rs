use crate::helpers::*;
use crate::ids::UTTER_INSIGNIFICANCE;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Utter Insignificance: Flash
// Enchant creature
// Enchanted creature loses all abilities and has base power and toughness 1/1.
// {2}{C}: Exile enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UTTER_INSIGNIFICANCE,
        "Utter Insignificance",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Flash])
    .with_ability(becomes(CharacteristicChanges {
        lose_all_abilities: true,
        set_base_pt: Some((1, 1)),
        ..Default::default()
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{C}")],
            vec![],
            Effect::exile(Objects::Attached),
        )
        .with_text("{2}{C}: Exile enchanted creature."),
    )
}
