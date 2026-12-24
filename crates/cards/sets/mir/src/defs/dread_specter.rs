use crate::ids::DREAD_SPECTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Dread Specter: Whenever this creature blocks or becomes blocked by a nonblack creature, destroy that creature at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREAD_SPECTER, "Dread Specter", "{3}{B}", &["Specter"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        blocked: Some(ObjectFilter::creature().not_color(Color::Black)),
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        by: Some(ObjectFilter::creature().not_color(Color::Black)),
                    },
                ]),
                vec![],
                Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
            )
            .with_text("Whenever this creature blocks or becomes blocked by a nonblack creature, destroy that creature at end of combat."),
        )
}
