use crate::ids::SUSPENSION_FIELD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Suspension Field: When this enchantment enters, you may exile target creature with toughness 3 or greater until this enchantment leaves the battlefield. (That creature returns under its owner's control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SUSPENSION_FIELD, "Suspension Field", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().min_toughness(3))],
            Effect::Optional {
                effect: Box::new(Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                }),
            },
        )
        .with_text("When this enchantment enters, you may exile target creature with toughness 3 or greater until this enchantment leaves the battlefield."),
    )
}
