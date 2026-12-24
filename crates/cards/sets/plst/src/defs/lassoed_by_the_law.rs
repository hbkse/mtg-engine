use crate::helpers::*;
use crate::ids::LASSOED_BY_THE_LAW;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lassoed by the Law: When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.
// When this enchantment enters, create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LASSOED_BY_THE_LAW, "Lassoed by the Law", "{3}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                create_mercenary(Amount::Fixed(1)),
            )
            .with_text("When this enchantment enters, create a 1/1 red Mercenary creature token with \"{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery.\""),
        )
}
