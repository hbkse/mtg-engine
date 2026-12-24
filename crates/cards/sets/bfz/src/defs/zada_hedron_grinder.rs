use crate::helpers::*;
use crate::ids::ZADA_HEDRON_GRINDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Zada, Hedron Grinder: Whenever you cast an instant or sorcery spell that targets only Zada, copy that spell for each other creature you control that the spell could target. Each copy targets a different one of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZADA_HEDRON_GRINDER, "Zada, Hedron Grinder", "{3}{R}", &["Goblin", "Ally"], 3, 3)
        .legendary()
        .with_ability(
            // Rule 707.10d: one copy for each other creature you control it
            // could target.
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    instant_or_sorcery_spell().targets_only(ObjectFilter::attached_self()),
                ),
                vec![],
                Effect::copy_spell_for_each_other_target(Objects::Triggering)
                    .among(ObjectFilter::creature().you_control()),
            )
            .with_text("Whenever you cast an instant or sorcery spell that targets only Zada, copy that spell for each other creature you control that the spell could target. Each copy targets a different one of those creatures."),
        )
}
