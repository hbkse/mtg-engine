use crate::ids::NOXIOUS_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Noxious Dragon: Flying
// When this creature dies, you may destroy target creature with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOXIOUS_DRAGON,
        "Noxious Dragon",
        "{4}{B}{B}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::creature().max_mana_value(3),
            )],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text(
            "When this creature dies, you may destroy target creature with mana value 3 or less.",
        ),
    )
}
