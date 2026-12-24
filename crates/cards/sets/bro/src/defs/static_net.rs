use crate::helpers::*;
use crate::ids::STATIC_NET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Static Net: When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.
// When this enchantment enters, you gain 2 life and create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STATIC_NET, "Static Net", "{3}{W}")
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
            Ability::when_enters(Effect::seq(vec![
                Effect::gain_life(2),
                create_powerstones(1),
            ]))
            .with_text("When this enchantment enters, you gain 2 life and create a tapped Powerstone token."),
        )
}
