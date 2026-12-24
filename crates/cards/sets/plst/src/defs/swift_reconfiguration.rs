use crate::helpers::*;
use crate::ids::SWIFT_RECONFIGURATION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;

// Swift Reconfiguration: Flash
// Enchant creature or Vehicle
// Enchanted permanent is a Vehicle artifact with crew 5 and it loses all other card types. (It's not a creature unless it's crewed.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SWIFT_RECONFIGURATION,
        "Swift Reconfiguration",
        "{W}",
        creature_or_vehicle(),
    )
    .with_keywords(&[Keyword::Flash])
    // Rules 205.1a / 613.1d: it keeps its supertypes, colors and abilities.
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![CardType::Artifact]),
        set_subtypes: Some(vec!["Vehicle".to_string()]),
        add_abilities: vec![Ability::crew(5)],
        ..Default::default()
    }))
}
