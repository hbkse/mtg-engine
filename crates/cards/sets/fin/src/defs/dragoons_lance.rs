use crate::helpers::*;
use crate::ids::DRAGOONS_LANCE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition};
use mtg_engine_core::target::ObjectFilter;

// Dragoon's Lance: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +1/+0 and is a Knight in addition to its other types.
// During your turn, equipped creature has flying.
// Gae Bolg — Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DRAGOONS_LANCE, "Dragoon's Lance", "{1}{W}", "{4}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Knight"]),
            ..Default::default()
        }))
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(Flying)),
            },
        ))
}
