use crate::helpers::*;
use crate::ids::MACHINISTS_ARSENAL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges};
use mtg_engine_core::target::ObjectFilter;

// Machinist's Arsenal: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +2/+2 for each artifact you control and is an Artificer in addition to its other types.
// Machina — Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let per_artifact = || Amount::Scaled(Box::new(artifacts_you_control()), 2);
    CardDefinition::equipment(MACHINISTS_ARSENAL, "Machinist's Arsenal", "{4}{W}", "{4}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: per_artifact(),
            toughness: per_artifact(),
        }))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Artificer"]),
            ..Default::default()
        }))
}
