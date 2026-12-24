use crate::helpers::*;
use crate::ids::OBLIVION_RING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Oblivion Ring: When this enchantment enters, exile another target nonland permanent.
// When this enchantment leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OBLIVION_RING, "Oblivion Ring", "{2}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().other())],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("When this enchantment enters, exile another target nonland permanent."),
        )
        // Rule 607.2a: linked to the ability above.
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::ExiledWithThis,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("When this enchantment leaves the battlefield, return the exiled card to the battlefield under its owner's control."),
        )
}
