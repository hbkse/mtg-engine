use crate::helpers::*;
use crate::ids::LIMINAL_HOLD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Liminal Hold: When this enchantment enters, exile up to one target nonland permanent an opponent controls until this enchantment leaves the battlefield. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIMINAL_HOLD, "Liminal Hold", "{3}{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls()).optional()],
            Effect::seq(vec![
                // Rule 610.3: it returns when this leaves the battlefield.
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
                Effect::gain_life(2),
            ]),
        )
        .with_text("When this enchantment enters, exile up to one target nonland permanent an opponent controls until this enchantment leaves the battlefield. You gain 2 life."),
    )
}
