use crate::helpers::*;
use crate::ids::CONCLAVE_TRIBUNAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Conclave Tribunal: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONCLAVE_TRIBUNAL, "Conclave Tribunal", "{3}{W}")
        .with_keywords(&[Keyword::Convoke])
        .with_ability(
            // Rule 610.3.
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
}
