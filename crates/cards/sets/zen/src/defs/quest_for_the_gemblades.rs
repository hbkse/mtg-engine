use crate::helpers::*;
use crate::ids::QUEST_FOR_THE_GEMBLADES;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Quest for the Gemblades: Whenever a creature you control deals combat damage to a creature, you may put a quest counter on this enchantment.
// Remove a quest counter from this enchantment and sacrifice it: Put four +1/+1 counters on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(QUEST_FOR_THE_GEMBLADES, "Quest for the Gemblades", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Creature,
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("Whenever a creature you control deals combat damage to a creature, you may put a quest counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::RemoveCounters {
                        counter: named("quest"),
                        count: 1,
                    },
                    Cost::SacrificeThis,
                ],
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 4),
            )
            .with_text("Remove a quest counter from this enchantment and sacrifice it: Put four +1/+1 counters on target creature."),
        )
}
