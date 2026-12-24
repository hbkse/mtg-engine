use crate::ids::ENLIGHTENED_ASCETIC;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Enlightened Ascetic: When this creature enters, you may destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENLIGHTENED_ASCETIC,
        "Enlightened Ascetic",
        "{1}{W}",
        &["Cat", "Monk"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may destroy target enchantment."),
    )
}
