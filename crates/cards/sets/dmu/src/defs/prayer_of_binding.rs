use crate::helpers::*;
use crate::ids::PRAYER_OF_BINDING;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Prayer of Binding: Flash. When this enchantment enters, exile up to one target nonland permanent an opponent controls until this enchantment leaves the battlefield. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRAYER_OF_BINDING, "Prayer of Binding", "{3}{W}")
        .with_keywords(&[Flash])
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls()).optional()],
            Effect::seq(vec![
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
                Effect::gain_life(2),
            ]),
        ).with_text("When this enchantment enters, exile up to one target nonland permanent an opponent controls until this enchantment leaves the battlefield. You gain 2 life."))
}
