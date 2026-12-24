use crate::ids::SAWTOOTH_OGRE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, That};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Sawtooth Ogre: Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAWTOOTH_OGRE, "Sawtooth Ogre", "{2}{R}{R}", &["Ogre"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        blocked: None,
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        by: None,
                    },
                ]),
                vec![],
                Effect::delayed(DelayedAt::EndOfCombat, Effect::damage(1, That::Triggering)),
            )
            .with_text("Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature at end of combat."),
        )
}
