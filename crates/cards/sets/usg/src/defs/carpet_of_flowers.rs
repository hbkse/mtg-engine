use crate::helpers::*;
use crate::ids::CARPET_OF_FLOWERS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Carpet of Flowers: At the beginning of each of your main phases, if you haven't added mana with this ability this turn, you may add X mana of any one color, where X is the number of Islands target opponent controls.
pub fn card() -> CardDefinition {
    let islands = || {
        count(
            ObjectFilter::permanent()
                .subtype("Island")
                .controlled_by_target(0),
        )
    };
    CardDefinition::enchantment(CARPET_OF_FLOWERS, "Carpet of Flowers", "{G}")
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::step_begins(Step::PrecombatMain, Who::You), Trigger::step_begins(Step::PostcombatMain, Who::You)]), vec![TargetSpec::opponent()], Effect::when(Condition::AmountAtLeast { amount: islands(), n: 1 }, Effect::Optional { effect: Box::new(Effect::seq(vec![Effect::DoneOnceThisTurn, Effect::produce(ManaProduce::ChoiceCounted { options: all_colors(), count: islands() })])) })).do_only_once_each_turn().with_text("At the beginning of each of your main phases, if you haven't added mana with this ability this turn, you may add X mana of any one color, where X is the number of Islands target opponent controls."))
}
