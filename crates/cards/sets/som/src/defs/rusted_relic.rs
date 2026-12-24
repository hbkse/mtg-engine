use crate::helpers::*;
use crate::ids::RUSTED_RELIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rusted Relic: Metalcraft — This artifact is a 5/5 Golem artifact creature as long as you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RUSTED_RELIC, "Rusted Relic", "{4}").with_ability(self_static(
        metalcraft(),
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_types: vec![CardType::Creature],
                add_subtypes: vec!["Golem".to_string()],
                set_base_pt: Some((5, 5)),
                ..Default::default()
            },
        },
    ))
}
