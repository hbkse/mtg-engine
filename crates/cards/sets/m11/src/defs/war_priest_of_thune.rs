use crate::ids::WAR_PRIEST_OF_THUNE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// War Priest of Thune: When this creature enters, you may destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_PRIEST_OF_THUNE,
        "War Priest of Thune",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        2,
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
