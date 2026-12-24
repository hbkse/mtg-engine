use crate::helpers::*;
use crate::ids::JINXED_CHOKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jinxed Choker: At the beginning of your end step, target opponent gains control of this artifact and puts a charge counter on it.
// At the beginning of your upkeep, this artifact deals damage to you equal to the number of charge counters on it.
// {3}: Put a charge counter on this artifact or remove one from it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JINXED_CHOKER, "Jinxed Choker", "{3}")
.with_ability(Ability::triggered(Trigger::your_end_step(), vec![TargetSpec::opponent()], Effect::seq(vec![
    Effect::GainControl { what: Objects::This, player: PlayerRef::Target(0), until_end_of_turn: false },
    Effect::performed_by(PlayerRef::Target(0), put_counters(Objects::This, named("charge"), 1)),
])).with_text("At the beginning of your end step, target opponent gains control of this artifact and puts a charge counter on it."))
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Controller), amount: charge_counters() }).with_text("At the beginning of your upkeep, this artifact deals damage to you equal to the number of charge counters on it."))
.with_ability(Ability::activated(vec![mana("{3}")], vec![], Effect::If {
    // Rule 608.2d: with no charge counter on it, removing one can't be chosen.
    condition: Condition::Matches { what: Objects::This, filter: ObjectFilter::permanent().with_counter(named("charge")) },
    then: Box::new(Effect::ChoiceOf(vec![put_counters(Objects::This, named("charge"), 1), remove_charge_counter()])),
    otherwise: Some(Box::new(put_counters(Objects::This, named("charge"), 1))),
}).with_text("{3}: Put a charge counter on this artifact or remove one from it."))
}
