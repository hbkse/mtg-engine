use crate::helpers::*;
use crate::ids::PALADINS_ARMS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Paladin's Arms: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +2/+1, has ward {1}, and is a Knight in addition to its other types.
// Lightbringer and Hero's Shield — Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(PALADINS_ARMS, "Paladin's Arms", "{2}{W}", "{4}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{1}", 0)),
        }))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Knight"]),
            ..Default::default()
        }))
}
