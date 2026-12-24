use crate::ids::VENOMOUS_DRAGONFLY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Venomous Dragonfly: Flying
// Whenever this creature blocks or becomes blocked by a creature, destroy that creature at end of combat.
// Rules 509.3b / 509.3d: once for each creature; 511.2: a delayed trigger.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VENOMOUS_DRAGONFLY, "Venomous Dragonfly", "{3}{G}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Flying])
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
