use crate::ids::SILKWRAP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silkwrap: When this enchantment enters, exile target creature with mana value 3 or less an opponent controls until this enchantment leaves the battlefield. (That creature returns under its owner's control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SILKWRAP, "Silkwrap", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls().max_mana_value(3),
            )],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this enchantment enters, exile target creature with mana value 3 or less an opponent controls until this enchantment leaves the battlefield."),
    )
}
