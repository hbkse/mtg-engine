use crate::helpers::*;
use crate::ids::BANISHMENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Banishment: Flash
// When this enchantment enters, exile target nonland permanent an opponent controls and all other nonland permanents your opponents control with the same name as that permanent until this enchantment leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BANISHMENT, "Banishment", "{3}{W}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                Effect::Exile {
                    what: target_and_namesakes(nonland_permanent().opponent_controls()),
                    until_source_leaves: true,
                },
            )
            .with_text("When this enchantment enters, exile target nonland permanent an opponent controls and all other nonland permanents your opponents control with the same name as that permanent until this enchantment leaves the battlefield."),
        )
}
