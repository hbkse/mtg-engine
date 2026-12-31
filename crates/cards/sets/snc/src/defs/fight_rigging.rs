use crate::helpers::*;
use crate::ids::FIGHT_RIGGING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Fight Rigging: Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. Then if you control a creature with power 7 or greater, you may play the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIGHT_RIGGING, "Fight Rigging", "{2}{G}")
        .with_ability(Ability::hideaway(5))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
                    Effect::when(
                        control_at_least(creatures_you_control().min_power(7), 1),
Effect::may_play_the_exiled_card(),
                    ),
                ]),
            )
            .with_text("At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. Then if you control a creature with power 7 or greater, you may play the exiled card without paying its mana cost."),
        )
}
