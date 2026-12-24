use crate::ids::SHIMMERWING_CHIMERA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Shimmerwing Chimera: Flying
// At the beginning of your upkeep, return up to one other target enchantment you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIMMERWING_CHIMERA,
        "Shimmerwing Chimera",
        "{3}{U}",
        &["Chimera"],
        3,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control()
                    .other(),
            )
            .optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("At the beginning of your upkeep, return up to one other target enchantment you control to its owner's hand."),
    )
}
