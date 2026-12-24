use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::GRIZZLED_WOLVERINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Grizzled Wolverine: {R}: This creature gets +2/+0 until end of turn. Activate only during the declare blockers step, only if at least one creature is blocking this creature, and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIZZLED_WOLVERINE,"Grizzled Wolverine","{1}{R}{R}",&["Wolverine"],2,2)
.with_ability(only_if(Ability::activated_once_per_turn(vec![mana("{R}")], vec![], Effect::pump_self(2, 0)), Condition::All(vec![Condition::DuringStep(Step::DeclareBlockers), one_exists(ObjectFilter::creature().blocking(ObjectFilter::attached_self()))])).with_text("{R}: This creature gets +2/+0 until end of turn. Activate only during the declare blockers step, only if at least one creature is blocking this creature, and only once each turn."))
}
