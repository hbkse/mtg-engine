use crate::helpers::*;
use crate::ids::ANT_MAN_COLONY_COMMANDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ant-Man, Colony Commander: Whenever Ant-Man attacks, you may pay {1}. When you do, put a +1/+1 counter on target creature.
// Whenever you put a +1/+1 counter on a creature, create a 1/1 green Insect creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANT_MAN_COLONY_COMMANDER,
        "Ant-Man, Colony Commander",
        "{1}{G}{U}",
        &["Human", "Rogue", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                // Rule 603.12: a reflexive trigger, its target chosen as it
                // triggers.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(plus_counter(0)),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Ant-Man attacks, you may pay {1}. When you do, put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::counters_put(
                ObjectFilter::creature(),
                CounterKind::PlusOnePlusOne,
                Who::You,
            ),
            vec![],
            Effect::create_tokens(token("msh", token_ids::INSECT_1_1_GREEN), 1),
        )
        .with_text("Whenever you put a +1/+1 counter on a creature, create a 1/1 green Insect creature token. This ability triggers only once each turn."),
    )
}
