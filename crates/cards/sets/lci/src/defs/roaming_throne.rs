use crate::helpers::*;
use crate::ids::ROAMING_THRONE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Roaming Throne: Ward {2}
// As this creature enters, choose a creature type.
// This creature is the chosen type in addition to its other types.
// If a triggered ability of another creature you control of the chosen type triggers, it triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROAMING_THRONE, "Roaming Throne", "{4}", &["Golem"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                add_chosen_type: true,
                ..Default::default()
            },
        }))
        // Rule 603.2d.
        .with_ability(Ability::Static(StaticAbility::triggers_additional_time(
            creatures_you_control().other().chosen_type(),
        )))
}
