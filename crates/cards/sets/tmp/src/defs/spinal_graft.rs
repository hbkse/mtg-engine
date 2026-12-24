use crate::ids::SPINAL_GRAFT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spinal Graft: Enchant creature
// Enchanted creature gets +3/+3.
// When enchanted creature becomes the target of a spell or ability, destroy that creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPINAL_GRAFT,
        "Spinal Graft",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached(), Who::Any),
            vec![],
            Effect::destroy_no_regeneration(Objects::TriggeringOther),
        )
        .with_text("When enchanted creature becomes the target of a spell or ability, destroy that creature. It can't be regenerated."),
    )
}
