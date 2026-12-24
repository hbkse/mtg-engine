use crate::ids::ARCHON_OF_THE_WILD_ROSE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Archon of the Wild Rose: Flying
// Other creatures you control that are enchanted by Auras you control have base power and toughness 4/4 and have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHON_OF_THE_WILD_ROSE,
        "Archon of the Wild Rose",
        "{2}{W}{W}",
        &["Archon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::creature()
            .you_control()
            .other()
            .has_attached(ObjectFilter::permanent().subtype("Aura").you_control()),
        changes: CharacteristicChanges {
            set_base_pt: Some((4, 4)),
            add_abilities: vec![Ability::Keyword(Flying)],
            ..Default::default()
        },
    }))
}
