use crate::ids::TANGLE_ASP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Tangle Asp: Whenever this creature blocks or becomes blocked by a creature, destroy that creature at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TANGLE_ASP, "Tangle Asp", "{1}{G}", &["Snake"], 1, 2)
.with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        blocked: Some(ObjectFilter::creature()),
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        by: Some(ObjectFilter::creature()),
                    },
                ]),
                vec![],
                Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
            )
            .with_text("Whenever this creature blocks or becomes blocked by a creature, destroy that creature at end of combat."),
        )
}
