use crate::ids::CLOUDCHASER_EAGLE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cloudchaser Eagle: Flying
// When this creature enters, destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDCHASER_EAGLE,
        "Cloudchaser Eagle",
        "{3}{W}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target enchantment."),
    )
}
