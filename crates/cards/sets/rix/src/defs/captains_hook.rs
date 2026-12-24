use crate::ids::CAPTAINS_HOOK;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Captain's Hook: Equipped creature gets +2/+0, has menace, and is a Pirate in addition to its other creature types. Whenever this Equipment becomes unattached from a permanent, destroy that permanent. Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CAPTAINS_HOOK, "Captain's Hook", "{3}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Pirate".into()],
                ..Default::default()
            },
        }))
        .with_ability(
            // Rule 603.10c: looks back.
            Ability::triggered(
                Trigger::BecomesUnattached,
                vec![],
                Effect::Destroy(Objects::Triggering),
            )
            .with_text("Whenever this Equipment becomes unattached from a permanent, destroy that permanent."),
        )
}
