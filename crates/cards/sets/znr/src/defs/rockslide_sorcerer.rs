use crate::helpers::*;
use crate::ids::ROCKSLIDE_SORCERER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rockslide Sorcerer: Whenever you cast an instant, sorcery, or Wizard spell, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROCKSLIDE_SORCERER,
        "Rockslide Sorcerer",
        "{3}{R}",
        &["Human", "Wizard", "Sorcerer"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    instant_or_sorcery_spell(),
                    ObjectFilter::spell().subtype("Wizard"),
                ]),
            ),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you cast an instant, sorcery, or Wizard spell, this creature deals 1 damage to any target."),
    )
}
