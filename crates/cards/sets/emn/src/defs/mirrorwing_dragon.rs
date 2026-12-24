use crate::helpers::*;
use crate::ids::MIRRORWING_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mirrorwing Dragon: Flying
// Whenever a player casts an instant or sorcery spell that targets only this creature, that player copies that spell for each other creature they control that the spell could target. Each copy targets a different one of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRRORWING_DRAGON, "Mirrorwing Dragon", "{3}{R}{R}", &["Dragon"], 4, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rules 707.10c-d: they copy it, for their other creatures.
            Ability::triggered(
                Trigger::casts(
                    Who::Any,
                    instant_or_sorcery_spell().targets_only(ObjectFilter::attached_self()),
                ),
                vec![],
                Effect::copy_spell_for_each_other_target(Objects::Triggering)
                    .among(ObjectFilter::creature().controlled_by(ControllerFilter::TriggeringPlayer))
                    .copied_by(PlayerRef::Triggering),
            )
            .with_text("Whenever a player casts an instant or sorcery spell that targets only this creature, that player copies that spell for each other creature they control that the spell could target. Each copy targets a different one of those creatures."),
        )
}
