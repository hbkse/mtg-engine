use crate::helpers::*;
use crate::ids::PUPPET_STRINGS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Puppet Strings: {2}, {T}: You may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PUPPET_STRINGS, "Puppet Strings", "{3}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("{2}, {T}: You may tap or untap target creature."),
    )
}
