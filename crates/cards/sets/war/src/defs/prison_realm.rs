use crate::helpers::*;
use crate::ids::PRISON_REALM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Prison Realm: When this enchantment enters, exile target creature or planeswalker an opponent controls until this enchantment leaves the battlefield.
// When this enchantment enters, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRISON_REALM, "Prison Realm", "{2}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    creature_or_planeswalker().opponent_controls(),
                )],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile target creature or planeswalker an opponent controls until this enchantment leaves the battlefield."),
        )
        .with_ability(
            Ability::when_enters(Effect::scry(1))
                .with_text("When this enchantment enters, scry 1."),
        )
}
