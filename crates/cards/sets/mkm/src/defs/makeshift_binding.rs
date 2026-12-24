use crate::helpers::opponents_creature;
use crate::ids::MAKESHIFT_BINDING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Makeshift Binding: When this enchantment enters, exile target creature an opponent controls until this enchantment leaves the battlefield. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MAKESHIFT_BINDING, "Makeshift Binding", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::seq(vec![
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
                Effect::gain_life(2),
            ]),
        )
        .with_text("When this enchantment enters, exile target creature an opponent controls until this enchantment leaves the battlefield. You gain 2 life."),
    )
}
