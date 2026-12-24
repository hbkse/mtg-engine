use crate::helpers::*;
use crate::ids::MINIMUS_CONTAINMENT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Minimus Containment: Enchant nonland permanent
// Enchanted permanent is a Treasure artifact with "{T}, Sacrifice this artifact: Add one mana of any color," and it loses all other abilities. (If it was a creature, it's no longer a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MINIMUS_CONTAINMENT,
        "Minimus Containment",
        "{2}{W}",
        nonland_permanent(),
    )
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![CardType::Artifact]),
        set_subtypes: Some(vec!["Treasure".into()]),
        lose_all_abilities: true,
        add_abilities: vec![crate::tokens::sacrifice_for_mana(1)],
        ..Default::default()
    }))
}
