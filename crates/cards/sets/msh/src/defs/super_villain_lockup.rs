use crate::ids::SUPER_VILLAIN_LOCKUP;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Super Villain Lockup: Flash
// When this enchantment enters, exile target tapped creature an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUPER_VILLAIN_LOCKUP, "Super Villain Lockup", "{1}{W}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().tapped(true).opponent_controls(),
                )],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile target tapped creature an opponent controls until this enchantment leaves the battlefield."),
        )
}
