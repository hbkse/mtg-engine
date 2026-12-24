use crate::helpers::*;
use crate::ids::MOCKERY_OF_NATURE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::TargetSpec;

// Mockery of Nature: Emerge {7}{G} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, you may destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOCKERY_OF_NATURE,
        "Mockery of Nature",
        "{9}",
        &["Eldrazi", "Beast"],
        6,
        5,
    )
    .with_ability(Ability::emerge("{7}{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Optional {
                effect: Box::new(Effect::Destroy(Objects::Target(0))),
            },
        )
        .with_text("When you cast this spell, you may destroy target artifact or enchantment."),
    )
}
