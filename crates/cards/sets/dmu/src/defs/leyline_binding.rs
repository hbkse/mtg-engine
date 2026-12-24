use crate::helpers::*;
use crate::ids::LEYLINE_BINDING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Leyline Binding: Flash
// Domain — This spell costs {1} less to cast for each basic land type among lands you control.
// When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_BINDING, "Leyline Binding", "{5}{W}")
        .with_keywords(&[Keyword::Flash])
        // Rule 118.7a: reduces generic mana only.
        .with_ability(Ability::CostsLessBy(domain()))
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
}
