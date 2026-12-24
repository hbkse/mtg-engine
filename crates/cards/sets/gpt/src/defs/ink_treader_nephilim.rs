use crate::helpers::*;
use crate::ids::INK_TREADER_NEPHILIM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ink-Treader Nephilim: Whenever a player casts an instant or sorcery spell, if that spell targets only this creature, copy the spell for each other creature that spell could target. Each copy targets a different one of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INK_TREADER_NEPHILIM,
        "Ink-Treader Nephilim",
        "{R}{G}{W}{U}",
        &["Nephilim"],
        3,
        3,
    )
    .with_ability(
        // Rule 707.10d: one copy for each other creature it could target.
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                instant_or_sorcery_spell().targets_only(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::copy_spell_for_each_other_target(Objects::Triggering).among(ObjectFilter::creature()),
        )
        .with_text("Whenever a player casts an instant or sorcery spell, if that spell targets only this creature, copy the spell for each other creature that spell could target. Each copy targets a different one of those creatures."),
    )
}
